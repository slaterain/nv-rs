//! The world draw recorded natively (`measure\dx9-removal` DESIGN.md B.1-B.6 and B.10, stage 1, PR
//! 1.1): the switch and the sections.
//!
//! `NV_NATIVE_DRAW` (read once, [`wanted`]): off unless `1`, `on`, `true` or `yes` in any case
//! ([`ON_WORDS`]; on by default from 2026-12-01, DESIGN F PR 1.3, until 2026-12-05: off again for
//! the final release because its stutter was never settled, HANDOVER.md section 4;
//! `NV_NATIVE_DRAW=1` draws without Direct3D 9 wherever wgpu alone draws). Not part of any preset:
//! the vanilla preset and the scripted, recorded and measured runs keep it, as they keep the
//! renderer they name (only wgpu
//! drawing alone takes it, so a run without `NV_D3D9=wgpu` is unchanged). With it each of the world
//! draw's two halves (`draw_thread`'s `call_first` and `call_second`) is a native section. Inside
//! one, the game's state
//! sets and draws on that thread do not reach the Direct3D 9 device model or the command stream: the
//! platform layer's device functions write them into a recording context (`d3d9_stream::native`),
//! and its packets reach the renderer as one command whenever anything else would enter the stream.
//! The platform layer installs the hooks ([`install`]); this crate cannot name its types.
//!
//! Stage 2 (DESIGN F, PR 2.1): two more passes of the frame are sections of their own ([`pass`]),
//! the shadow maps (`ShadowSceneNode::UpdateDynamicShadows`, `00b5b880`, which draws each light's
//! map through `MTRenderFrustumDepthMap`, `00b9f780`) and the water (`TESWaterSystem`'s update,
//! `004e1bc0`: the reflections and depth maps of the water groups). Both set render targets and
//! clear them, which the sections take as packet entries since PR 2.0.
//!
//! PR 2.2 adds two more: the first person (the rest of the frame's draw, `00875110`: the depth-only
//! clear before the arms, or JIP's `ToggleDepthClear` point in its place, the rendered menu's
//! scene, the first-person node, the overlay) and the extra scenes (`00b6c0d0`, the one function
//! that draws an accumulator's scene outside the world draw: the 3D menus' scenes, the Pip-Boy's
//! screen, the HUD's 3D scene with the scope, the cube maps, the local map, JIP's rendered
//! textures and minimap). A scene drawn inside another pass (the water's reflections, a shadow map,
//! the first person's menu scene) is that pass's; only the main thread opens a pass's section.
//!
//! Stage 3's PR 3.1 adds the image space (the scene's effects chain `00b55ac0` -> `00b97900`, HDR,
//! bloom, the cinematic and damage looks, depth of field and its mask, and every effect drawn on its
//! own through `00b97550`: the menus' background blur, the 3D menus' screen effect) and the 3D menus
//! (the whole draw of one: its target and clear, its scene, its screen effect; the rendered menus
//! with the Pip-Boy, the minigames, the HUD's 3D scene, the frame's rendered-menu passes).
//!
//! Stage 3's PR 3.2 adds the interface (`InterfaceManager::Render`: the HUD and the tile menus, the
//! loading screen's and the start menu's, with the menu strips' clears and the device's reset after
//! them), the movies (a movie frame's clear, scene and fixed-function screen draws, not its
//! present) and the frame's own draws and calls between its passes (the sun's occlusion query after
//! the world draw, the screen margins' scissor, the side bars' clears). After it the game's drawing makes no draw outside a section on the sections'
//! thread; the platform layer's log names any caller that still does.
//!
//! Stage 4's PR 4.1 moves the first kinds of resources (DESIGN B.2, B.7): the game's shaders and
//! vertex declarations are made for the renderer directly ([`create_shader`],
//! [`create_declaration`]) and counted by the layer ([`add_ref`], [`release`]), not through the
//! Direct3D 9 device or their own Direct3D 9 interface, which traps ([`Resources`]). PR 4.2 moves
//! the vertex and index buffers the same way: the geometry manager makes them ([`create_buffer`])
//! and the game's code locks, unlocks and describes them ([`lock`], [`unlock`], [`buffer_desc`])
//! through the layer.
//!
//! Never with the kept draw records (`NV_DRAW_ITEMS` on or `check`) or the drawing thread
//! (`NV_DRAW_THREAD`): both keep state of their own around the same calls. The platform layer also
//! refuses a section (its `open` answers false) unless wgpu alone draws (not `NV_D3D9=real`, the
//! `real,wgpu` tee, or Windows' fallback to the real Direct3D 9), and while `NV_D3D9_RECORD`
//! records the stream (its tools read Direct3D 9 commands, not packets).

use crate::abi::AbiFn;
use crate::Engine;
use std::cell::Cell;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering::Relaxed};
use std::sync::OnceLock;

/// What a section records: a world-draw half, or one of the frame's other passes ([`pass`]).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Pass {
    /// One of the world draw's two halves (`00b6ba20`, `00b6b930`).
    Half = 0,
    /// The shadow maps (`00b5b880`): each shadow light's depth map.
    ShadowMaps = 1,
    /// The water (`004e1bc0`): the water groups' reflections and depth maps; and (PR 3.2) the
    /// frame's water pass after the first person (`00875e40`'s accumulator draw `00b65550`).
    Water = 2,
    /// The first person (`00875110`): the depth-only clear (or JIP's skipped point), the rendered
    /// menu's scene, the first-person node, the overlay.
    FirstPerson = 3,
    /// An extra scene drawn outside the world draw (`00b6c0d0`): a 3D menu, the Pip-Boy's screen,
    /// the HUD's 3D scene, a cube map, the local map, JIP's rendered textures and minimap.
    Scene = 4,
    /// The image space (`00b55ac0`: the scene's effects chain `00b97900` and the texture stages it
    /// resets; `00b97550`: one effect drawn on its own, as the menus' background blur and the 3D
    /// menus' screen effect are). Depth of field and its mask are effects of the chain.
    ImageSpace = 5,
    /// A 3D menu's whole draw: its target and clear, its scene (an extra scene inside it), its
    /// screen effect (image space inside it). The rendered menus (`007fba00`: the Pip-Boy, the
    /// terminals, the race menu's `007fe1f0`), the minigames, the HUD's 3D scene (`0077f0d0`) and
    /// the frame's rendered-menu passes (`00875bf0`, `008761e0`).
    Menu = 6,
    /// The interface's draw (`InterfaceManager::Render`, `00713fb0`: the viewport and the menu
    /// strips' clears, the menus' scenes (extra scenes inside it), the device's reset after them):
    /// the HUD and the tile menus in a frame, the loading screen's and the start menu's. Its reset
    /// ends the frame and presents it (`00b6b730`: the renderer's end of frame and display): a
    /// boundary of the section (the packets before it go first); the present itself is stage 5's.
    Interface = 7,
    /// A movie's frame (`Movie::Update`, `00ec1060`: its clear, viewport and scene, the frame's
    /// fixed-function screen draws `00ebff30`; not its present, which stays the device's).
    Movie = 8,
    /// The frame's own draws and calls between its passes: the sun's occlusion query (`006426a0`:
    /// the world pass calls it after its halves; inside the first person it is that section's),
    /// and in the world frame `00870bd0` the screen margins' scissor `00b4f540`, its end `00b540d0`
    /// and the side bars' clears; and a render-target group's begin (`00b6b7d0`, its targets and
    /// clear, from `00b6b890` / `00b6b8d0` and the local map; `00b6b840`) outside another pass.
    Frame = 9,
}

impl Pass {
    /// How many kinds there are (the platform layer counts each).
    pub const KINDS: usize = 10;

    /// Its place in a table of [`Pass::KINDS`].
    #[inline]
    pub const fn index(self) -> usize {
        self as usize
    }
}

// The last kind closes the tables (REVIEW-1282 nit 4): a kind added after it must move this line
// and raise `KINDS`, or the platform layer's tables would be one short.
const _: () = assert!(Pass::Frame as usize + 1 == Pass::KINDS);

/// The platform layer's side ([`install`]).
pub struct Hooks {
    /// A section of `pass` opens on this thread (the model's state taken as the section's); false:
    /// refused. `serial` is the section's number ([`Section::open_as`]): a record of its thread
    /// unwinding out of it names it ([`take_abandoned`]).
    pub open: fn(&mut Engine, pass: Pass, serial: u64) -> bool,
    /// The section ends: the model takes the section's state, the packets go into the stream.
    pub close: fn(&mut Engine),
    /// The layer's own function for a call of the device's vtable slot `slot` (its byte offset)
    /// that sections take at the device entry (`real_threads`) and how many words after `this` it
    /// takes; `None` for every other slot.
    pub own: fn(slot: u32) -> Option<(AbiFn, usize)>,
    /// That function called on `this` with `args` (the words after `this`) as it takes them, with no
    /// words in between: its answer. Only for a slot [`Hooks::own`] names, with the words its form
    /// takes; inside a section whose half holds the device lock, when the function registered at
    /// the slot's address is the layer's own.
    pub entry: fn(&mut Engine, this: u32, slot: u32, args: &[u32]) -> u32,
    /// The recording context written straight from the typed draw code's calls ([`Direct`]).
    pub direct: Direct,
    /// The same writes checked (`NV_NATIVE_DRAW_CHECK`, [`check_on`]): each call the direct write
    /// for its kind would take is made through the layer's taking function instead, on the same
    /// state, and what the two did is compared (the answer, no load or fallback, the recording
    /// context in every part with the packets written, the objects' counts); a difference is
    /// counted and written to the log. The game goes on with what the taking function did.
    pub check: Direct,
    /// The shaders and vertex declarations made for the renderer directly (stage 4, PR 4.1:
    /// [`create_shader`], [`create_declaration`], [`add_ref`], [`release`]).
    pub resources: Resources,
}

/// The platform layer's side of the resources the game makes natively (`measure\dx9-removal`
/// DESIGN.md B.2 and B.7, stage 4, PR 4.1): the game's shaders and vertex declarations. With
/// [`resources_on`], the game's code that made them through the Direct3D 9 device
/// (`CreateVertexShader`, `CreatePixelShader`, `CreateVertexDeclaration`) and counted them through
/// their own interface (`AddRef`, `Release`) calls these instead: no device vtable, no device entry,
/// no Direct3D 9 interface. The object's address stays the handle the game keeps where it kept the
/// Direct3D 9 pointer (B.2: during the transition the handle is the model's object, so the bindings,
/// the sections and the render side name it as before), and its creation reaches the renderer's
/// shader converter and its executor's table in the stream's order. The object's own table is a
/// trapping one: a call through it stops the run naming its caller (code that still treats it as a
/// Direct3D 9 object).
pub struct Resources {
    /// Whether the layer makes this run's shaders and declarations natively (as a section opens:
    /// wgpu alone draws, the stream not recorded).
    pub on: fn(&Engine) -> bool,
    /// `CreateVertexShader` (`pixel` false) or `CreatePixelShader` of `device` with the function's
    /// tokens at `function`, the object written to `out`: the call's answer.
    pub create_shader: fn(&mut Engine, device: u32, pixel: bool, function: u32, out: u32) -> u32,
    /// `CreateVertexDeclaration` of `device` with the elements at `elements` (up to and including
    /// `D3DDECL_END`), the object written to `out`: the call's answer.
    pub create_declaration: fn(&mut Engine, device: u32, elements: u32, out: u32) -> u32,
    /// A native object's count raised (what its `AddRef` answered): the count after.
    pub add_ref: fn(&mut Engine, object: u32) -> u32,
    /// A native object's count given back (what its `Release` answered): the count after; the
    /// object goes when nothing holds it.
    pub release: fn(&mut Engine, object: u32) -> u32,
    /// `CreateVertexBuffer` or `CreateIndexBuffer` of `device` (stage 4, PR 4.2), the object
    /// written to `out`: the call's answer.
    pub create_buffer: fn(&mut Engine, device: u32, buffer: NewBuffer, out: u32) -> u32,
    /// A native buffer's `Lock(offset, size, out, flags)`: the call's answer.
    pub lock: fn(&mut Engine, buffer: u32, offset: u32, size: u32, out: u32, flags: u32) -> u32,
    /// A native buffer's `Unlock()`: the call's answer.
    pub unlock: fn(&mut Engine, buffer: u32) -> u32,
    /// A native buffer's `GetDesc(out)`: the call's answer.
    pub buffer_desc: fn(&mut Engine, buffer: u32, out: u32) -> u32,
    /// Whether `device`'s create slot at byte offset `slot` still reaches the layer's own function
    /// (REVIEW-1303 low 3): a mod that replaced the slot's word or registered over its function makes
    /// the object, so the creation goes through the slot ([`create_shader`] and its kin answer `None`).
    pub slot_own: fn(&Engine, device: u32, slot: u32) -> bool,
    /// `CreateTexture` or `CreateCubeTexture` of `device` (stage 4, PR 4.3), the object written to
    /// `out`: the call's answer.
    pub create_texture: fn(&mut Engine, device: u32, texture: NewTexture, out: u32) -> u32,
    /// A call of a native texture's or of one of its levels' interface ([`TextureCall`]): the
    /// call's answer.
    pub texture: fn(&mut Engine, call: TextureCall) -> u32,
    /// The code address of a native object's table's first slot: an object whose table starts with
    /// it is a native one.
    pub trap_code: u32,
}

/// A texture's creation (stage 4, PR 4.3, [`create_texture`]): the words `CreateTexture` or
/// `CreateCubeTexture` takes after the device, but the out word.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NewTexture {
    /// `CreateCubeTexture`, whose edge is `width` (`height` is not passed); else `CreateTexture`.
    pub cube: bool,
    pub width: u32,
    pub height: u32,
    /// Levels (0: the whole chain).
    pub levels: u32,
    /// `D3DUSAGE_*`.
    pub usage: u32,
    /// `D3DFORMAT`.
    pub format: u32,
    /// `D3DPOOL_*`.
    pub pool: u32,
    /// The shared handle word (Direct3D 9Ex only; the game passes 0).
    pub shared: u32,
}

impl NewTexture {
    /// The device's slot that makes it: `CreateTexture` (+0x5c) or `CreateCubeTexture` (+0x64).
    pub fn slot(&self) -> u32 {
        if self.cube {
            0x64
        } else {
            0x5c
        }
    }

    /// The slot's words after the device, the out word at `out`.
    fn words(&self, out: u32) -> Vec<u32> {
        let rest = [
            self.levels,
            self.usage,
            self.format,
            self.pool,
            out,
            self.shared,
        ];
        if self.cube {
            [&[self.width][..], &rest].concat()
        } else {
            [&[self.width, self.height][..], &rest].concat()
        }
    }
}

/// A call of a native texture's interface (`IDirect3DTexture9`, `IDirect3DCubeTexture9`) or of a
/// native texture's level's (`IDirect3DSurface9`), stage 4, PR 4.3: what the game's code asks of
/// the texture the layer made ([`create_texture`]) with no vtable read and no call by address.
/// `face` is a cube texture's (0 to 5; 0 for a plain texture).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TextureCall {
    /// `GetType()`: `D3DRTYPE_TEXTURE` (3) or `D3DRTYPE_CUBETEXTURE` (5).
    Type { texture: u32 },
    /// `SetLOD(lod)`: the old one.
    SetLod { texture: u32, lod: u32 },
    /// `GetLevelCount()`.
    LevelCount { texture: u32 },
    /// `GetLevelDesc(level, out)`: a `D3DSURFACE_DESC`.
    LevelDesc { texture: u32, level: u32, out: u32 },
    /// `GetSurfaceLevel(level, out)` or a cube's `GetCubeMapSurface(face, level, out)`: the level,
    /// counted with the texture.
    Level {
        texture: u32,
        face: u32,
        level: u32,
        out: u32,
    },
    /// `LockRect(level, locked, rect, flags)` (a cube's with its face first).
    Lock {
        texture: u32,
        face: u32,
        level: u32,
        locked: u32,
        rect: u32,
        flags: u32,
    },
    /// `UnlockRect(level)` (a cube's with its face first).
    Unlock { texture: u32, face: u32, level: u32 },
    /// A level's `GetDesc(out)`.
    SurfaceDesc { surface: u32, out: u32 },
    /// A level's `LockRect(locked, rect, flags)`.
    SurfaceLock {
        surface: u32,
        locked: u32,
        rect: u32,
        flags: u32,
    },
    /// A level's `UnlockRect()`.
    SurfaceUnlock { surface: u32 },
}

/// A vertex or index buffer's creation (stage 4, PR 4.2, [`create_buffer`]): the words
/// `CreateVertexBuffer` or `CreateIndexBuffer` takes after the device, but the out word.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NewBuffer {
    /// `CreateIndexBuffer` (else `CreateVertexBuffer`).
    pub index: bool,
    /// The buffer's bytes.
    pub length: u32,
    /// `D3DUSAGE_*`.
    pub usage: u32,
    /// The vertex buffer's FVF, or the index buffer's format (`D3DFMT_INDEX16` or `_INDEX32`).
    pub format: u32,
    /// `D3DPOOL_*`.
    pub pool: u32,
    /// The shared handle word (Direct3D 9Ex only; the game passes 0).
    pub shared: u32,
}

/// The recording context written straight from the device entry (DESIGN F, PR 1.2), one function
/// a kind of call, each taking the call's values as they are: when the layer's function for the
/// call would take it into this thread's section of `this` with nothing else to do first (the
/// section open and loaded, no refusal, no wrong-argument answer, no object let go of for good),
/// the same stores and counts done here, answering true (the call's answer is `D3D_OK`); false,
/// with nothing done, otherwise (the call then goes to [`Hooks::entry`] or the usual way, which
/// answer it in full). Called under the same conditions as [`Hooks::entry`], and only while
/// nothing watches this thread's device calls.
pub struct Direct {
    /// `SetRenderState(state, value)`.
    pub render_state: fn(&mut Engine, this: u32, state: u32, value: u32) -> bool,
    /// `SetTextureStageState(stage, kind, value)`.
    pub stage_state: fn(&mut Engine, this: u32, stage: u32, kind: u32, value: u32) -> bool,
    /// `SetSamplerState(sampler, kind, value)`.
    pub sampler_state: fn(&mut Engine, this: u32, sampler: u32, kind: u32, value: u32) -> bool,
    /// `SetTexture(sampler, texture)`.
    pub texture: fn(&mut Engine, this: u32, sampler: u32, texture: u32) -> bool,
    /// `SetStreamSource(stream, buffer, offset, stride)`.
    pub stream_source:
        fn(&mut Engine, this: u32, stream: u32, buffer: u32, offset: u32, stride: u32) -> bool,
    /// The one-word bindings by slot: `SetVertexDeclaration` (0x15c), `SetFVF` (0x164),
    /// `SetVertexShader` (0x170), `SetIndices` (0x1a0), `SetPixelShader` (0x1ac).
    pub binding: fn(&mut Engine, this: u32, slot: u32, object: u32) -> bool,
    /// `Set{Vertex,Pixel}ShaderConstant{F,I,B}(start, data, count)`, `kind` 0 to 5 as
    /// [`constant_kind`] numbers the slots.
    pub constants: fn(&mut Engine, this: u32, kind: u8, start: u32, data: u32, count: u32) -> bool,
    /// `DrawPrimitive(kind, start, count)`.
    pub draw: fn(&mut Engine, this: u32, kind: u32, start: u32, count: u32) -> bool,
    /// `DrawIndexedPrimitive(kind, base vertex, min index, vertices, start index, count)`.
    #[allow(clippy::type_complexity)]
    pub draw_indexed: fn(
        &mut Engine,
        this: u32,
        kind: u32,
        base_vertex: u32,
        min_index: u32,
        vertices: u32,
        start_index: u32,
        count: u32,
    ) -> bool,
    /// `SetTransform(state, matrix)`.
    pub transform: fn(&mut Engine, this: u32, state: u32, matrix: u32) -> bool,
}

/// The device slots [`Direct`] writes, a bit for each slot word from 0xb0 (`slot_bit`).
pub const DIRECT_SLOTS: u128 = {
    let slots: [u32; 19] = [
        0xb0, 0xe4, 0x104, 0x10c, 0x114, 0x144, 0x148, 0x15c, 0x164, 0x170, 0x178, 0x180, 0x188,
        0x190, 0x1a0, 0x1ac, 0x1b4, 0x1bc, 0x1c4,
    ];
    let mut bits = 0u128;
    let mut i = 0;
    while i < slots.len() {
        bits |= 1 << ((slots[i] - 0xb0) / 4);
        i += 1;
    }
    bits
};

/// The bit of device slot `slot` (its byte offset) in a mask of slots from 0xb0 ([`DIRECT_SLOTS`]).
#[inline(always)]
pub const fn slot_bit(slot: u32) -> u128 {
    if slot < 0xb0 || slot >= 0xb0 + 4 * 128 || slot % 4 != 0 {
        return 0;
    }
    1 << ((slot - 0xb0) / 4)
}

/// The constant kind (0 to 5: vertex F, I, B, pixel F, I, B) of a constant set's device slot.
#[inline(always)]
pub const fn constant_kind(slot: u32) -> Option<u8> {
    Some(match slot {
        0x178 => 0,
        0x180 => 1,
        0x188 => 2,
        0x1b4 => 3,
        0x1bc => 4,
        0x1c4 => 5,
        _ => return None,
    })
}

/// A call of a slot [`DIRECT_SLOTS`] names, as the words after `this`, written straight in
/// through `d` (the function for its kind, the words decoded as the layer's function for the slot
/// decodes them); false, with nothing done, for anything else.
pub fn direct_words(d: &Direct, e: &mut Engine, this: u32, slot: u32, a: &[u32]) -> bool {
    match (slot, a) {
        (0xb0, &[state, matrix]) => (d.transform)(e, this, state, matrix),
        (0xe4, &[state, value]) => (d.render_state)(e, this, state, value),
        (0x104, &[sampler, texture]) => (d.texture)(e, this, sampler, texture),
        (0x10c, &[stage, kind, value]) => (d.stage_state)(e, this, stage, kind, value),
        (0x114, &[sampler, kind, value]) => (d.sampler_state)(e, this, sampler, kind, value),
        (0x144, &[kind, start, count]) => (d.draw)(e, this, kind, start, count),
        (0x148, &[kind, base_vertex, min_index, vertices, start_index, count]) => (d.draw_indexed)(
            e,
            this,
            kind,
            base_vertex,
            min_index,
            vertices,
            start_index,
            count,
        ),
        (0x15c | 0x164 | 0x170 | 0x1a0 | 0x1ac, &[object]) => (d.binding)(e, this, slot, object),
        (0x190, &[stream, buffer, offset, stride]) => {
            (d.stream_source)(e, this, stream, buffer, offset, stride)
        }
        (_, &[start, data, count]) => match constant_kind(slot) {
            Some(kind) => (d.constants)(e, this, kind, start, data, count),
            None => false,
        },
        _ => false,
    }
}

static HOOKS: OnceLock<&'static Hooks> = OnceLock::new();

/// The platform layer's hooks for every engine of the run (the first call wins).
pub fn install(hooks: &'static Hooks) {
    let _ = HOOKS.set(hooks);
}

/// Whether a native resource has ever been made in this process: [`add_ref`]'s and [`release`]'s
/// first test, a plain load, so a run without them reads nothing else.
static MADE: AtomicBool = AtomicBool::new(false);

thread_local! {
    /// Tests: [`resources_on`]'s answer on this thread whatever `NV_NATIVE_DRAW` says (0: the run's
    /// own; 1 off, 2 on).
    static RESOURCES_FOR_TESTS: Cell<u8> = const { Cell::new(0) };
}

/// Tests: the native resources on or off on this thread from now on (`None`: the run's own answer,
/// [`resources_on`]), so tests side by side keep their own.
#[doc(hidden)]
pub fn resources_for_tests(on: Option<bool>) {
    RESOURCES_FOR_TESTS.with(|r| r.set(on.map_or(0, |on| 1 + u8::from(on))));
}

/// Whether this run makes the game's shaders, vertex declarations and vertex and index buffers
/// natively ([`Resources`]): `NV_NATIVE_DRAW` wants it ([`wanted`], off unless turned on), the
/// kept draw records are off, the drawing thread is off and the platform layer agrees
/// ([`Resources::on`]: wgpu alone draws). Asked at each creation: the game's shader package at
/// start, a declaration when a geometry's layout changes, and the geometry manager's buffers
/// (about 11,000 on the whole mods route).
pub fn resources_on(e: &Engine) -> bool {
    let wanted = match RESOURCES_FOR_TESTS.with(Cell::get) {
        0 => wanted(),
        n => n == 2,
    };
    wanted
        && crate::draw_items::mode() == crate::draw_items::Mode::Off
        // Never with the drawing thread, as the sections (REVIEW-1303 nit 3).
        && !crate::draw_thread::is_on(e)
        && HOOKS.get().is_some_and(|h| (h.resources.on)(e))
}

/// `device`'s `CreateVertexShader` (`pixel` false) or `CreatePixelShader` (the function at
/// `function`, the object written to `out`) made natively when [`resources_on`] ([`Resources`]):
/// the call's answer, as the device's slot answers it. `None` (nothing done): the caller makes it
/// through the device's slot as before.
pub fn create_shader(
    e: &mut Engine,
    device: u32,
    pixel: bool,
    function: u32,
    out: u32,
) -> Option<u32> {
    if !resources_on(e) || !slot_own(e, device, if pixel { 0x1a8 } else { 0x16c }) {
        return None;
    }
    let h = HOOKS.get()?;
    MADE.store(true, Relaxed);
    Some((h.resources.create_shader)(e, device, pixel, function, out))
}

/// `device`'s `CreateVertexDeclaration` (the elements at `elements`, the object written to `out`)
/// made natively when [`resources_on`], as [`create_shader`].
pub fn create_declaration(e: &mut Engine, device: u32, elements: u32, out: u32) -> Option<u32> {
    if !resources_on(e) || !slot_own(e, device, 0x158) {
        return None;
    }
    let h = HOOKS.get()?;
    MADE.store(true, Relaxed);
    Some((h.resources.create_declaration)(e, device, elements, out))
}

/// `device`'s `CreateVertexBuffer` or `CreateIndexBuffer` (`buffer`, the object written to `out`)
/// made natively when [`resources_on`] (stage 4, PR 4.2), as [`create_shader`]: the call's answer,
/// as the device's slot answers it; `None`: the caller makes it through the device's slot.
pub fn create_buffer(e: &mut Engine, device: u32, buffer: NewBuffer, out: u32) -> Option<u32> {
    if !resources_on(e) || !slot_own(e, device, if buffer.index { 0x6c } else { 0x68 }) {
        return None;
    }
    let h = HOOKS.get()?;
    MADE.store(true, Relaxed);
    Some((h.resources.create_buffer)(e, device, buffer, out))
}

/// Whether `device`'s create slot `slot` still reaches the layer ([`Resources::slot_own`]).
fn slot_own(e: &Engine, device: u32, slot: u32) -> bool {
    HOOKS
        .get()
        .is_some_and(|h| (h.resources.slot_own)(e, device, slot))
}

/// `device`'s `CreateVertexBuffer` or `CreateIndexBuffer`, made natively when it can be
/// ([`create_buffer`]), else through the device's slot (26 or 27) as before: the call's answer. The
/// geometry manager's creations call this.
pub fn make_buffer(e: &mut Engine, device: u32, b: NewBuffer, out: u32) -> crate::abi::Ret {
    match create_buffer(e, device, b, out) {
        Some(hr) => crate::abi::RetVal::into_ret(hr),
        None => {
            let slot = if b.index { 0x6c } else { 0x68 };
            e.vcall(
                device,
                slot,
                &[b.length, b.usage, b.format, b.pool, out, b.shared],
            )
        }
    }
}

/// `IDirect3DVertexBuffer9::Lock` and `IDirect3DIndexBuffer9::Lock` (slot 11).
const SLOT_LOCK: u32 = 0x2c;
/// `Unlock` (slot 12).
const SLOT_UNLOCK: u32 = 0x30;
/// `GetDesc` (slot 13).
const SLOT_GET_DESC: u32 = 0x34;

/// `buffer->Lock(offset, size, out, flags)` for the game's code that locks a vertex or index buffer
/// (stage 4, PR 4.2): a native buffer's lock taken by the layer ([`Resources::lock`]: no vtable, no
/// call by address), any other buffer's own slot as before. Dynamic geometry locks many times a
/// frame, so off this is one load more than the slot's call.
#[inline]
pub fn lock(
    e: &mut Engine,
    buffer: u32,
    offset: u32,
    size: u32,
    out: u32,
    flags: u32,
) -> crate::abi::Ret {
    match native_object(e, buffer) {
        Some(r) => crate::abi::RetVal::into_ret((r.lock)(e, buffer, offset, size, out, flags)),
        None => e.vcall(buffer, SLOT_LOCK, &[offset, size, out, flags]),
    }
}

/// `buffer->Unlock()`, as [`lock`].
#[inline]
pub fn unlock(e: &mut Engine, buffer: u32) -> crate::abi::Ret {
    match native_object(e, buffer) {
        Some(r) => crate::abi::RetVal::into_ret((r.unlock)(e, buffer)),
        None => e.vcall(buffer, SLOT_UNLOCK, &[]),
    }
}

/// `buffer->GetDesc(out)` (a `D3DVERTEXBUFFER_DESC` or `D3DINDEXBUFFER_DESC` written to `out`), as
/// [`lock`].
pub fn buffer_desc(e: &mut Engine, buffer: u32, out: u32) -> crate::abi::Ret {
    match native_object(e, buffer) {
        Some(r) => crate::abi::RetVal::into_ret((r.buffer_desc)(e, buffer, out)),
        None => e.vcall(buffer, SLOT_GET_DESC, &[out]),
    }
}

/// `D3DUSAGE_RENDERTARGET` and `D3DUSAGE_DEPTHSTENCIL`: textures drawn into, PR 4.4's.
const TARGET_USAGE: u32 = 0x1 | 0x2;

/// Whether this run makes the game's textures and cube textures natively too (stage 4, PR 4.3):
/// [`resources_on`] and `NV_NATIVE_TEXTURES` one of [`ON_WORDS`] ([`textures_wanted`]). Off by
/// default: in the route's off/on comparison on a busy machine (2026-12-04) both runs with them
/// stuttered more in Doc's house than both without, and a quiet comparison decides the default. A
/// test that chose the resources on its thread ([`resources_for_tests`]) has the textures with them.
pub fn textures_on(e: &Engine) -> bool {
    let wanted = match RESOURCES_FOR_TESTS.with(Cell::get) {
        0 => textures_wanted(),
        n => n == 2,
    };
    wanted && resources_on(e)
}

/// `NV_NATIVE_TEXTURES` (read once): one of [`ON_WORDS`] in any case turns the native textures on
/// ([`textures_on`]); unset or any other word, off.
pub fn textures_wanted() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| parse(std::env::var("NV_NATIVE_TEXTURES").ok().as_deref()))
}

/// `device`'s `CreateTexture` or `CreateCubeTexture` (`texture`, the object written to `out`) made
/// natively when [`textures_on`] (stage 4, PR 4.3), as [`create_buffer`]: the call's answer, as
/// the device's slot answers it; `None`: the caller makes it through the device's slot. Textures
/// drawn into (render targets, depth) stay the device's until PR 4.4.
pub fn create_texture(e: &mut Engine, device: u32, texture: NewTexture, out: u32) -> Option<u32> {
    if texture.usage & TARGET_USAGE != 0 || !textures_on(e) || !slot_own(e, device, texture.slot())
    {
        return None;
    }
    let h = HOOKS.get()?;
    MADE.store(true, Relaxed);
    Some((h.resources.create_texture)(e, device, texture, out))
}

/// `device`'s `CreateTexture` or `CreateCubeTexture`, made natively when it can be
/// ([`create_texture`]), else through the device's slot as before: the call's answer.
pub fn make_texture(e: &mut Engine, device: u32, texture: NewTexture, out: u32) -> crate::abi::Ret {
    match create_texture(e, device, texture, out) {
        Some(hr) => crate::abi::RetVal::into_ret(hr),
        None => e.vcall(device, texture.slot(), &texture.words(out)),
    }
}

/// `IDirect3DResource9::GetType` (slot 10).
const SLOT_TYPE: u32 = 0x28;
/// `IDirect3DBaseTexture9::SetLOD` (slot 11).
const SLOT_SET_LOD: u32 = 0x2c;
/// `IDirect3DBaseTexture9::GetLevelCount` (slot 13).
const SLOT_LEVEL_COUNT: u32 = 0x34;
/// `IDirect3DTexture9::GetLevelDesc` (slot 17).
const SLOT_LEVEL_DESC: u32 = 0x44;
/// `GetSurfaceLevel` / `GetCubeMapSurface` (slot 18).
const SLOT_LEVEL: u32 = 0x48;
/// `LockRect` (slot 19).
const SLOT_LOCK_RECT: u32 = 0x4c;
/// `UnlockRect` (slot 20).
const SLOT_UNLOCK_RECT: u32 = 0x50;
/// `IDirect3DSurface9::GetDesc` (slot 12).
const SLOT_SURFACE_DESC: u32 = 0x30;
/// `IDirect3DSurface9::LockRect` (slot 13).
const SLOT_SURFACE_LOCK: u32 = 0x34;
/// `IDirect3DSurface9::UnlockRect` (slot 14).
const SLOT_SURFACE_UNLOCK: u32 = 0x38;

/// `call` on `object`: a native texture's or level's taken by the layer ([`Resources::texture`]),
/// any other object's own slot `slot` with `words` as before. Off this is one load more than the
/// slot's call.
#[inline]
fn texture_call(
    e: &mut Engine,
    object: u32,
    call: TextureCall,
    slot: u32,
    words: &[u32],
) -> crate::abi::Ret {
    match native_object(e, object) {
        Some(r) => crate::abi::RetVal::into_ret((r.texture)(e, call)),
        None => e.vcall(object, slot, words),
    }
}

/// `texture->GetType()` for the game's code that asks a texture's kind (stage 4, PR 4.3).
pub fn texture_type(e: &mut Engine, texture: u32) -> crate::abi::Ret {
    texture_call(e, texture, TextureCall::Type { texture }, SLOT_TYPE, &[])
}

/// `texture->SetLOD(lod)`: the old one.
pub fn set_lod(e: &mut Engine, texture: u32, lod: u32) -> crate::abi::Ret {
    let call = TextureCall::SetLod { texture, lod };
    texture_call(e, texture, call, SLOT_SET_LOD, &[lod])
}

/// `texture->GetLevelCount()`.
pub fn level_count(e: &mut Engine, texture: u32) -> crate::abi::Ret {
    let call = TextureCall::LevelCount { texture };
    texture_call(e, texture, call, SLOT_LEVEL_COUNT, &[])
}

/// `texture->GetLevelDesc(level, out)` (a `D3DSURFACE_DESC` written to `out`).
pub fn level_desc(e: &mut Engine, texture: u32, level: u32, out: u32) -> crate::abi::Ret {
    let call = TextureCall::LevelDesc {
        texture,
        level,
        out,
    };
    texture_call(e, texture, call, SLOT_LEVEL_DESC, &[level, out])
}

/// `texture->GetSurfaceLevel(level, out)`: the level written to `out`, counted with the texture.
pub fn surface_level(e: &mut Engine, texture: u32, level: u32, out: u32) -> crate::abi::Ret {
    let call = TextureCall::Level {
        texture,
        face: 0,
        level,
        out,
    };
    texture_call(e, texture, call, SLOT_LEVEL, &[level, out])
}

/// `cube->GetCubeMapSurface(face, level, out)`, as [`surface_level`].
pub fn cube_surface(e: &mut Engine, cube: u32, face: u32, level: u32, out: u32) -> crate::abi::Ret {
    let call = TextureCall::Level {
        texture: cube,
        face,
        level,
        out,
    };
    texture_call(e, cube, call, SLOT_LEVEL, &[face, level, out])
}

/// `texture->LockRect(level, locked, rect, flags)`: a level's bytes handed out (a
/// `D3DLOCKED_RECT` written to `locked`).
pub fn lock_rect(
    e: &mut Engine,
    texture: u32,
    level: u32,
    locked: u32,
    rect: u32,
    flags: u32,
) -> crate::abi::Ret {
    let call = TextureCall::Lock {
        texture,
        face: 0,
        level,
        locked,
        rect,
        flags,
    };
    texture_call(
        e,
        texture,
        call,
        SLOT_LOCK_RECT,
        &[level, locked, rect, flags],
    )
}

/// `cube->LockRect(face, level, locked, rect, flags)`, as [`lock_rect`].
pub fn cube_lock_rect(
    e: &mut Engine,
    cube: u32,
    face: u32,
    level: u32,
    locked: u32,
    rect: u32,
    flags: u32,
) -> crate::abi::Ret {
    let call = TextureCall::Lock {
        texture: cube,
        face,
        level,
        locked,
        rect,
        flags,
    };
    let words = [face, level, locked, rect, flags];
    texture_call(e, cube, call, SLOT_LOCK_RECT, &words)
}

/// `texture->UnlockRect(level)`.
pub fn unlock_rect(e: &mut Engine, texture: u32, level: u32) -> crate::abi::Ret {
    let call = TextureCall::Unlock {
        texture,
        face: 0,
        level,
    };
    texture_call(e, texture, call, SLOT_UNLOCK_RECT, &[level])
}

/// `cube->UnlockRect(face, level)`.
pub fn cube_unlock_rect(e: &mut Engine, cube: u32, face: u32, level: u32) -> crate::abi::Ret {
    let call = TextureCall::Unlock {
        texture: cube,
        face,
        level,
    };
    texture_call(e, cube, call, SLOT_UNLOCK_RECT, &[face, level])
}

/// `surface->GetDesc(out)` for the game's code that describes a texture's level.
pub fn surface_desc(e: &mut Engine, surface: u32, out: u32) -> crate::abi::Ret {
    let call = TextureCall::SurfaceDesc { surface, out };
    texture_call(e, surface, call, SLOT_SURFACE_DESC, &[out])
}

/// `surface->LockRect(locked, rect, flags)`.
pub fn surface_lock(
    e: &mut Engine,
    surface: u32,
    locked: u32,
    rect: u32,
    flags: u32,
) -> crate::abi::Ret {
    let call = TextureCall::SurfaceLock {
        surface,
        locked,
        rect,
        flags,
    };
    texture_call(e, surface, call, SLOT_SURFACE_LOCK, &[locked, rect, flags])
}

/// `surface->UnlockRect()`.
pub fn surface_unlock(e: &mut Engine, surface: u32) -> crate::abi::Ret {
    let call = TextureCall::SurfaceUnlock { surface };
    texture_call(e, surface, call, SLOT_SURFACE_UNLOCK, &[])
}

/// The layer's resource side when `object` is a native shader, declaration, buffer, texture or
/// texture's level (its table starts with [`Resources::trap_code`]); `None` for every other
/// object, at once (one load) when none was ever made.
#[inline]
fn native_object(e: &Engine, object: u32) -> Option<&'static Resources> {
    if !MADE.load(Relaxed) || object == 0 {
        return None;
    }
    let h = HOOKS.get()?;
    let table = e.mem.u32(object);
    (e.mem.u32(table) == h.resources.trap_code).then_some(&h.resources)
}

/// Whether `object` is a shader, declaration or buffer made natively ([`create_shader`],
/// [`create_declaration`], [`create_buffer`]).
pub fn is_native(e: &Engine, object: u32) -> bool {
    native_object(e, object).is_some()
}

/// `object->AddRef()` (its slot 4) for the game's code that counts a shader, declaration or buffer:
/// a native one's count raised by the layer ([`Resources::add_ref`]), any other object's own slot as before.
/// The answer is the count after.
pub fn add_ref(e: &mut Engine, object: u32) -> crate::abi::Ret {
    match native_object(e, object) {
        Some(r) => crate::abi::RetVal::into_ret((r.add_ref)(e, object)),
        None => e.vcall(object, 4, &[]),
    }
}

/// `object->Release()` (its slot 8), as [`add_ref`].
pub fn release(e: &mut Engine, object: u32) -> crate::abi::Ret {
    match native_object(e, object) {
        Some(r) => crate::abi::RetVal::into_ret((r.release)(e, object)),
        None => e.vcall(object, 8, &[]),
    }
}

/// The platform layer's hooks, once installed.
#[inline]
pub fn hooks() -> Option<&'static Hooks> {
    HOOKS.get().copied()
}

/// Tests: off makes the device entry leave a section's calls to the usual way ([`Hooks::entry`]),
/// so a test can run the same calls both ways.
static ENTRY_OFF: AtomicBool = AtomicBool::new(false);

/// Tests: the device entry's taking of a section's calls on or off for every engine from now on.
#[doc(hidden)]
pub fn entry_for_tests(on: bool) {
    ENTRY_OFF.store(!on, Relaxed);
    crate::real_threads::native_look_again();
}

/// Whether the device entry takes a section's calls ([`entry_for_tests`]).
#[inline]
pub fn entry_on() -> bool {
    !ENTRY_OFF.load(Relaxed)
}

/// Tests: off makes the device entry leave out the direct writes ([`Hooks::direct`]), so a test
/// can run the same calls through [`Hooks::entry`] alone.
static DIRECT_OFF: AtomicBool = AtomicBool::new(false);

/// Tests: the device entry's direct writes into the section on or off for every engine from now
/// on.
#[doc(hidden)]
pub fn direct_for_tests(on: bool) {
    DIRECT_OFF.store(!on, Relaxed);
    crate::real_threads::native_look_again();
}

/// Whether the device entry writes a section's calls straight into it ([`direct_for_tests`]).
#[inline]
pub fn direct_on() -> bool {
    !DIRECT_OFF.load(Relaxed)
}

/// Tests: the direct writes checked ([`check_for_tests`]).
static CHECK_ON: AtomicBool = AtomicBool::new(false);

/// Tests: the direct writes checked against the layer's taking functions ([`Hooks::check`]) on or
/// off for every engine from now on (`NV_NATIVE_DRAW_CHECK=1` turns it on for a run).
#[doc(hidden)]
pub fn check_for_tests(on: bool) {
    CHECK_ON.store(on, Relaxed);
    crate::real_threads::native_look_again();
}

/// Whether the device entry checks its direct writes ([`Hooks::check`]): `NV_NATIVE_DRAW_CHECK`
/// is one of [`ON_WORDS`] ([`parse`], read once), or a test turned it on. Looked at once a half,
/// with the device entry's other conditions.
pub fn check_on() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    CHECK_ON.load(Relaxed)
        || *ON.get_or_init(|| parse(std::env::var("NV_NATIVE_DRAW_CHECK").ok().as_deref()))
}

/// `NV_NATIVE_DRAW_CHECK` (and the platform's `NV_NATIVE_DRAW_STATS`): one of [`ON_WORDS`] in any
/// case, spaces around it trimmed, turns it on (REVIEW-1339 nit 1: `ON` or `true` left it off).
pub fn parse(word: Option<&str>) -> bool {
    word.map(str::trim)
        .is_some_and(|word| ON_WORDS.iter().any(|on| word.eq_ignore_ascii_case(on)))
}

/// The words that turn `NV_NATIVE_DRAW`, `NV_NATIVE_TEXTURES`, `NV_NATIVE_DRAW_CHECK` and
/// `NV_NATIVE_DRAW_STATS` on, in any case ([`parse`]; the twin of [`OFF_WORDS`]).
pub const ON_WORDS: [&str; 4] = ["1", "on", "true", "yes"];

/// The words that turned `NV_NATIVE_DRAW` off while it was on by default ([`parse_wanted`], in any
/// case; REVIEW-1336 nit 2: `OFF`, `False` or `no` left it on before).
pub const OFF_WORDS: [&str; 4] = ["0", "off", "false", "no"];

/// On unless one of [`OFF_WORDS`] in any case, spaces around it trimmed (unset: on): how [`wanted`]
/// read `NV_NATIVE_DRAW` from DESIGN F PR 1.3 until 2026-12-05. To turn native drawing on by
/// default again, have [`wanted`] call this instead of [`parse`].
pub fn parse_wanted(word: Option<&str>) -> bool {
    let Some(word) = word.map(str::trim) else {
        return true;
    };
    !OFF_WORDS.iter().any(|off| word.eq_ignore_ascii_case(off))
}

#[cfg(any(test, feature = "test-support"))]
thread_local! {
    /// Tests: [`wanted`]'s answer on this thread whatever `NV_NATIVE_DRAW` says (`None`: the run's
    /// own).
    static WANTED_FOR_TESTS: Cell<Option<bool>> = const { Cell::new(None) };
}

/// Tests: the sections and the native resources wanted or not on this thread from now on (`None`:
/// the run's own answer, [`wanted`]), so a test of the old way keeps it whatever the default is.
#[cfg(any(test, feature = "test-support"))]
#[doc(hidden)]
pub fn wanted_for_tests(on: Option<bool>) {
    WANTED_FOR_TESTS.with(|w| w.set(on));
}

/// Whether the run wants native sections and resources (`NV_NATIVE_DRAW`, read once): off unless
/// `NV_NATIVE_DRAW` is one of [`ON_WORDS`] ([`parse`]; off by default since 2026-12-05). Where they
/// are taken is the platform layer's to say (wgpu alone drawing, the stream not recorded) and the
/// drawing thread's and the kept draw records' (never with either).
pub fn wanted() -> bool {
    #[cfg(any(test, feature = "test-support"))]
    if let Some(on) = WANTED_FOR_TESTS.with(Cell::get) {
        return on;
    }
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| parse(std::env::var("NV_NATIVE_DRAW").ok().as_deref()))
}

/// Whether a section has ever opened in this process: the device functions' first test, a plain
/// load, so a run without sections reads no thread-local.
static EVER: AtomicBool = AtomicBool::new(false);

thread_local! {
    static IN_SECTION: Cell<bool> = const { Cell::new(false) };
}

/// Whether this thread is inside a native section: the device functions take its calls then.
#[inline]
pub fn in_section() -> bool {
    EVER.load(Relaxed) && IN_SECTION.with(Cell::get)
}

/// Whether a section has ever opened in this process (a plain load): the device entry's first
/// test, so a run without sections reads no thread-local there.
#[inline(always)]
pub fn ever() -> bool {
    EVER.load(Relaxed)
}

/// One world-draw half as a native section ([`Section::begin`], [`Section::end`]). A half that
/// panics leaves through the guard's drop, which only clears this thread's flag (no engine there);
/// the platform layer's next `open` closes the section left open first. The section's number
/// ([`SERIAL`]); 0 when none opened.
pub struct Section(u64);

/// The sections' numbers: each [`Section::open_as`] takes the next one (the first is 1), so a
/// number names one section of the process for good.
static SERIAL: AtomicU64 = AtomicU64::new(0);

/// The sections a drop left without their end: the thread unwound out of it (a panic, a C++ throw,
/// the thread's exit). The platform layer's next open on another thread may then end that section in
/// its place (REVIEW-1297 low 1: the loading thread's interface section left open refused every
/// later section on main). Each record is the thread's id and the section's number (REVIEW-1303
/// nit 1): it names that one section, so a record left by a section that was then ended some other
/// way (a nested guard's, whose section the same thread's next open ended) never hands over a
/// section that thread opened since.
static ABANDONED: std::sync::Mutex<Vec<(std::thread::ThreadId, u64)>> =
    std::sync::Mutex::new(Vec::new());

/// Whether the thread `id` left its section number `serial` open by unwinding out of it
/// ([`ABANDONED`]); the record taken (the caller ends that section). A record of another of that
/// thread's sections is no answer here.
pub fn take_abandoned(id: std::thread::ThreadId, serial: u64) -> bool {
    let mut a = ABANDONED
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    let found = a.iter().position(|r| *r == (id, serial));
    if let Some(at) = found {
        a.swap_remove(at);
    }
    found.is_some()
}

impl Section {
    /// Opens a section on this thread when the run asked for them and nothing refuses it.
    /// `others` is whether something else keeps state around the halves' calls (the drawing
    /// thread): no section then.
    #[inline]
    pub fn begin(e: &mut Engine, others: bool) -> Section {
        if !wanted() || others {
            return Section(0);
        }
        Section::open(e)
    }

    /// Opens a section of a world-draw half on this thread whatever `NV_NATIVE_DRAW` says (the
    /// platform layer's tests), unless the kept draw records are on or the platform layer refuses.
    #[cold]
    #[inline(never)]
    pub fn open(e: &mut Engine) -> Section {
        Section::open_as(e, Pass::Half)
    }

    /// [`Section::open`] for a section of `pass`.
    #[cold]
    #[inline(never)]
    pub fn open_as(e: &mut Engine, pass: Pass) -> Section {
        if crate::draw_items::mode() != crate::draw_items::Mode::Off {
            return Section(0);
        }
        let Some(h) = HOOKS.get() else {
            return Section(0);
        };
        let serial = SERIAL.fetch_add(1, Relaxed) + 1;
        if !(h.open)(e, pass, serial) {
            return Section(0);
        }
        EVER.store(true, Relaxed);
        IN_SECTION.with(|s| s.set(true));
        // The device entry looks at its conditions again in each section.
        crate::real_threads::native_look_again();
        Section(serial)
    }

    /// The section ends (nothing when none opened).
    #[inline]
    pub fn end(mut self, e: &mut Engine) {
        if std::mem::take(&mut self.0) != 0 {
            IN_SECTION.with(|s| s.set(false));
            crate::real_threads::native_look_again();
            if let Some(h) = HOOKS.get() {
                (h.close)(e);
            }
        }
    }
}

impl Drop for Section {
    fn drop(&mut self) {
        if self.0 != 0 {
            IN_SECTION.with(|s| s.set(false));
            // Left without its end: the platform layer may end it from another thread.
            ABANDONED
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner)
                .push((std::thread::current().id(), self.0));
            crate::real_threads::native_look_again();
        }
    }
}

thread_local! {
    /// The frame's pass this thread runs ([`pass`]), with or without a section.
    static PASS_NOW: Cell<Option<Pass>> = const { Cell::new(None) };
}

/// The frame's pass (outside the world-draw halves) this thread is running ([`pass`]), whether or
/// not a section records it; `None` outside one. What the tests read to see where a pass's calls
/// run.
pub fn pass_now() -> Option<Pass> {
    PASS_NOW.with(Cell::get)
}

/// [`PASS_NOW`] for one pass, the one before put back when dropped (also when the pass panics).
struct Now(Option<Pass>);

impl Now {
    #[inline]
    fn enter(pass: Pass) -> Now {
        #[cfg(any(test, feature = "test-support"))]
        testing::ENTERED.with(|n| n.set(n.get() + 1));
        Now(PASS_NOW.with(|p| p.replace(Some(pass))))
    }
}

impl Drop for Now {
    #[inline]
    fn drop(&mut self) {
        PASS_NOW.with(|p| p.set(self.0));
    }
}

/// `f`, one of the frame's passes outside the world-draw halves (the shadow maps, the water: DESIGN
/// F, PR 2.1; the first person, the extra scenes: PR 2.2; the image space, the 3D menus: PR 3.1;
/// the interface, the movies, the frame's own calls: PR 3.2), run on `e`'s thread as a native section
/// of `pass` when the run asked for sections (`NV_NATIVE_DRAW`), unless this thread is in a section
/// already (a pass inside a half or another pass: that section takes its calls), it is neither the
/// main thread (the device's sections are the main thread's; another thread's calls are boundaries
/// of them) nor a pass [`off_main`] allows elsewhere, the drawing thread is on for the run (it keeps state of its own around the halves' device
/// calls, as for the halves), or [`Section::open_as`] refuses. With its section, the pass's device
/// calls hold the device lock as a half's do (`real_threads::DirectHalf`), so the device entry takes
/// them into the section. Off: `f` alone.
#[inline]
pub fn pass<R>(e: &mut Engine, pass: Pass, f: impl FnOnce(&mut Engine) -> R) -> R {
    let _now = Now::enter(pass);
    if !wanted() {
        return f(e);
    }
    section_pass(e, pass, f)
}

/// [`pass`] whatever `NV_NATIVE_DRAW` says (tests).
#[doc(hidden)]
pub fn pass_for_tests<R>(e: &mut Engine, pass: Pass, f: impl FnOnce(&mut Engine) -> R) -> R {
    let _now = Now::enter(pass);
    section_pass(e, pass, f)
}

/// Whether a pass of `pass` may be a section on a thread other than the main one: the interface
/// (PR 3.2), which the loading screen's thread (`LoadingMenu`'s `ThreadProc`, `0078d490`) draws
/// while main loads. The platform layer has one section open a device at a time: a pass on another
/// thread while one is open opens none (that thread's calls are boundaries of the open one).
#[inline]
pub fn off_main(pass: Pass) -> bool {
    pass == Pass::Interface
}

/// [`pass`]'s section, when one opens.
fn section_pass<R>(e: &mut Engine, pass: Pass, f: impl FnOnce(&mut Engine) -> R) -> R {
    // The drawing thread asked for the run (one load when it is off for every run): a run's own
    // test, so another engine's drawing thread (tests run side by side) changes nothing here.
    if in_section()
        || !(off_main(pass) || crate::thread_host::on_main(e))
        || crate::draw_thread::is_on(e)
    {
        return f(e);
    }
    let section = Section::open_as(e, pass);
    let direct = (section.0 != 0).then(|| crate::real_threads::DirectHalf::begin(e));
    let r = f(e);
    // The section ends with the device lock still held, as a half's does.
    section.end(e);
    drop(direct);
    r
}

/// Other crates' unit tests of the game's code that makes and counts shaders and declarations
/// (stage 4, PR 4.1): a stand-in platform layer whose resources are plain objects in the engine's
/// memory, every call written down on this thread. Sections never open with it.
#[cfg(any(test, feature = "test-support"))]
#[doc(hidden)]
pub mod testing {
    use super::*;
    use std::cell::RefCell;

    /// The stand-in's trap code: a native object's table starts with it.
    pub const TRAP: u32 = 0x7f7f_0000;

    thread_local! {
        static TAKEN: RefCell<Vec<String>> = const { RefCell::new(Vec::new()) };
    }

    fn took(what: String) {
        TAKEN.with(|t| t.borrow_mut().push(what));
    }

    /// A native object: its table (one word, [`TRAP`]) and its count at +4, written to `out`.
    fn object(e: &mut Engine, out: u32) -> u32 {
        let table = e.mem.alloc(4);
        e.mem.set_u32(table, TRAP);
        let object = e.mem.alloc(8);
        e.mem.set_u32(object, table);
        e.mem.set_u32(object + 4, 1);
        e.mem.set_u32(out, object);
        object
    }

    const NONE: Direct = Direct {
        render_state: |_, _, _, _| false,
        stage_state: |_, _, _, _, _| false,
        sampler_state: |_, _, _, _, _| false,
        texture: |_, _, _, _| false,
        stream_source: |_, _, _, _, _, _| false,
        binding: |_, _, _, _| false,
        constants: |_, _, _, _, _, _| false,
        draw: |_, _, _, _, _| false,
        draw_indexed: |_, _, _, _, _, _, _, _| false,
        transform: |_, _, _, _| false,
    };

    static STAND_IN: Hooks = Hooks {
        open: |_, _, _| false,
        close: |_| {},
        own: |_| None,
        entry: |_, _, _, _| 0,
        direct: NONE,
        check: NONE,
        resources: Resources {
            // Only on a thread that turned it on ([`native_on`]): whatever `NV_NATIVE_DRAW` says,
            // another test of the same process (the first install wins) keeps the old way.
            on: |_| RESOURCES_FOR_TESTS.with(Cell::get) == 2,
            create_shader: |e, device, pixel, function, out| {
                let o = object(e, out);
                let kind = if pixel { "pixel" } else { "vertex" };
                took(format!(
                    "{kind} shader {o:#x} of {device:#x} from {function:#x}"
                ));
                0
            },
            create_declaration: |e, device, elements, out| {
                let o = object(e, out);
                took(format!(
                    "declaration {o:#x} of {device:#x} from {elements:#x}"
                ));
                0
            },
            add_ref: |e, object| {
                let n = e.mem.u32(object + 4) + 1;
                e.mem.set_u32(object + 4, n);
                took(format!("add_ref {object:#x} -> {n}"));
                n
            },
            release: |e, object| {
                let n = e.mem.u32(object + 4).wrapping_sub(1);
                e.mem.set_u32(object + 4, n);
                took(format!("release {object:#x} -> {n}"));
                n
            },
            create_buffer: |e, device, b, out| {
                let o = buffer_object(e, b, out);
                let kind = if b.index { "index" } else { "vertex" };
                took(format!(
                    "{kind} buffer {o:#x} of {device:#x}: {} bytes, usage {:#x}, format {:#x}, pool {}",
                    b.length, b.usage, b.format, b.pool
                ));
                0
            },
            lock: |e, buffer, offset, size, out, flags| {
                e.mem.set_u32(out, e.mem.u32(buffer + 8) + offset);
                took(format!(
                    "lock {buffer:#x} at {offset:#x}, {size:#x} bytes, flags {flags:#x}"
                ));
                0
            },
            unlock: |_, buffer| {
                took(format!("unlock {buffer:#x}"));
                0
            },
            buffer_desc: |e, buffer, out| {
                // `D3DVERTEXBUFFER_DESC` (Format `D3DFMT_VERTEXDATA`, Type 6, Usage, Pool, Size,
                // FVF) or `D3DINDEXBUFFER_DESC` (Format, Type 7, Usage, Pool, Size).
                let [index, length, usage, format, pool] =
                    [0xc, 0x10, 0x14, 0x18, 0x1c].map(|at| e.mem.u32(buffer + at));
                let words: Vec<u32> = if index != 0 {
                    vec![format, 7, usage, pool, length]
                } else {
                    vec![100, 6, usage, pool, length, format]
                };
                for (i, w) in words.into_iter().enumerate() {
                    e.mem.set_u32(out + 4 * i as u32, w);
                }
                took(format!("desc {buffer:#x}"));
                0
            },
            slot_own: |_, _, _| true,
            create_texture: |e, device, t, out| {
                let o = texture_object(e, t, out);
                let kind = if t.cube { "cube" } else { "plain" };
                took(format!(
                    "{kind} texture {o:#x} of {device:#x}: {}x{}, {} levels, usage {:#x}, format {:#x}, pool {}",
                    t.width, t.height, t.levels, t.usage, t.format, t.pool
                ));
                0
            },
            texture: |e, call| {
                took(format!("{call:x?}"));
                texture_answer(e, call)
            },
            trap_code: TRAP,
        },
    };

    /// A native texture of the stand-in: its table (one word, [`TRAP`]), its count at +4, its top
    /// level's bytes' block at +8 (what a lock of any level hands out), then whether it is a cube,
    /// its width, height, levels, usage, format and pool (+0xc to +0x24), written to `out`.
    fn texture_object(e: &mut Engine, t: NewTexture, out: u32) -> u32 {
        let table = e.mem.alloc(4);
        e.mem.set_u32(table, TRAP);
        let object = e.mem.alloc(0x28);
        e.mem.set_u32(object, table);
        e.mem.set_u32(object + 4, 1);
        let height = if t.cube { t.width } else { t.height };
        let bits = e.mem.alloc((4 * t.width * height).max(4));
        e.mem.set_u32(object + 8, bits);
        let levels = if t.levels == 0 {
            32 - t.width.max(height).leading_zeros()
        } else {
            t.levels
        };
        for (at, word) in [
            (0xc, u32::from(t.cube)),
            (0x10, t.width),
            (0x14, height),
            (0x18, levels),
            (0x1c, t.usage),
            (0x20, t.format),
            (0x24, t.pool),
        ] {
            e.mem.set_u32(object + at, word);
        }
        e.mem.set_u32(out, object);
        object
    }

    /// The stand-in's answer to a native texture's or level's `call`: a level is a native object
    /// of the stand-in whose words are its texture's ([`texture_object`]'s layout, the count its
    /// own); a lock hands out the top level's block, pitch four bytes a pixel; descriptions are the
    /// top level's (`D3DSURFACE_DESC`: format, type 1, usage, pool, 0, 0, width, height).
    fn texture_answer(e: &mut Engine, call: TextureCall) -> u32 {
        let desc = |e: &mut Engine, object: u32, out: u32| {
            let [format, usage, pool, width, height] =
                [0x20, 0x1c, 0x24, 0x10, 0x14].map(|at| e.mem.u32(object + at));
            for (i, w) in [format, 1, usage, pool, 0, 0, width, height]
                .into_iter()
                .enumerate()
            {
                e.mem.set_u32(out + 4 * i as u32, w);
            }
        };
        let lock = |e: &mut Engine, object: u32, locked: u32| {
            e.mem.set_u32(locked, 4 * e.mem.u32(object + 0x10));
            e.mem.set_u32(locked + 4, e.mem.u32(object + 8));
        };
        match call {
            TextureCall::Type { texture } => {
                if e.mem.u32(texture + 0xc) != 0 {
                    5
                } else {
                    3
                }
            }
            TextureCall::SetLod { .. } => 0,
            TextureCall::LevelCount { texture } => e.mem.u32(texture + 0x18),
            TextureCall::LevelDesc { texture, out, .. } => {
                desc(e, texture, out);
                0
            }
            TextureCall::Level { texture, out, .. } => {
                let level = e.mem.alloc(0x28);
                let words = e.mem.bytes(texture, 0x28);
                e.mem.write(level, &words);
                e.mem.set_u32(level + 4, 1);
                e.mem.set_u32(out, level);
                let n = e.mem.u32(texture + 4) + 1;
                e.mem.set_u32(texture + 4, n);
                0
            }
            TextureCall::Lock {
                texture, locked, ..
            } => {
                lock(e, texture, locked);
                0
            }
            TextureCall::SurfaceDesc { surface, out } => {
                desc(e, surface, out);
                0
            }
            TextureCall::SurfaceLock {
                surface, locked, ..
            } => {
                lock(e, surface, locked);
                0
            }
            TextureCall::Unlock { .. } | TextureCall::SurfaceUnlock { .. } => 0,
        }
    }

    /// A native texture of the stand-in for a test to give the game's code (its count 1), as
    /// [`create_texture`] makes it.
    pub fn native_texture(e: &mut Engine, t: NewTexture) -> u32 {
        let out = e.mem.alloc(4);
        let o = texture_object(e, t, out);
        MADE.store(true, Relaxed);
        o
    }

    /// A native buffer: its table (one word, [`TRAP`]), its count at +4, its bytes' block at +8
    /// (what its lock hands out), then whether it holds indices and its length, usage, format and
    /// pool (+0xc to +0x1c, what its description answers), written to `out`.
    fn buffer_object(e: &mut Engine, b: NewBuffer, out: u32) -> u32 {
        let table = e.mem.alloc(4);
        e.mem.set_u32(table, TRAP);
        let object = e.mem.alloc(0x20);
        e.mem.set_u32(object, table);
        e.mem.set_u32(object + 4, 1);
        let bits = e.mem.alloc(b.length.max(4));
        e.mem.set_u32(object + 8, bits);
        for (at, word) in [
            (0xc, u32::from(b.index)),
            (0x10, b.length),
            (0x14, b.usage),
            (0x18, b.format),
            (0x1c, b.pool),
        ] {
            e.mem.set_u32(object + at, word);
        }
        e.mem.set_u32(out, object);
        object
    }

    /// A native buffer of the stand-in for a test to give the game's code (its count 1), as
    /// [`create_buffer`] makes it.
    pub fn native_buffer(e: &mut Engine, b: NewBuffer) -> u32 {
        let out = e.mem.alloc(4);
        let o = buffer_object(e, b, out);
        MADE.store(true, Relaxed);
        o
    }

    /// The stand-in installed (unless a layer is already: the first install wins), the native
    /// resources on for this thread ([`resources_for_tests`]) and its record emptied. Off again with
    /// `resources_for_tests(None)`.
    pub fn native_on() {
        install(&STAND_IN);
        resources_for_tests(Some(true));
        TAKEN.with(|t| t.borrow_mut().clear());
    }

    /// What the stand-in took on this thread since [`native_on`], emptied.
    pub fn taken() -> Vec<String> {
        TAKEN.with(|t| std::mem::take(&mut *t.borrow_mut()))
    }

    thread_local! {
        /// The frame's passes this thread entered ([`pass`]).
        pub(super) static ENTERED: Cell<u64> = const { Cell::new(0) };
    }

    /// How many of the frame's passes ([`pass`], [`pass_for_tests`]) this thread has entered, with
    /// or without a section: a test sees a pass that was entered for nothing.
    pub fn passes_entered() -> u64 {
        ENTERED.with(Cell::get)
    }

    /// A native object of the stand-in for a test to give the game's code (its count 1).
    pub fn native_object(e: &mut Engine) -> u32 {
        let out = e.mem.alloc(4);
        let o = object(e, out);
        MADE.store(true, Relaxed);
        o
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;

    #[test]
    fn parse_words() {
        // NV_NATIVE_DRAW_CHECK: off unless asked for.
        assert!(parse(Some("1")));
        assert!(parse(Some(" on ")));
        assert!(!parse(Some("0")));
        assert!(!parse(Some("off")));
        assert!(!parse(None));
        // Any case, and true or yes (REVIEW-1339 nit 1).
        for on in ["ON", "On", "true", "TRUE", " True ", "yes", "YES", "Yes"] {
            assert!(parse(Some(on)), "{on}");
        }
        for off in ["", "2", "no", "false", "onward", "yess", "OFF"] {
            assert!(!parse(Some(off)), "{off}");
        }
        // parse_wanted: on unless turned off (NV_NATIVE_DRAW from DESIGN F PR 1.3 to 2026-12-05).
        assert!(parse_wanted(None));
        assert!(parse_wanted(Some("1")));
        assert!(parse_wanted(Some(" on ")));
        assert!(parse_wanted(Some("")));
        assert!(!parse_wanted(Some("0")));
        assert!(!parse_wanted(Some(" off ")));
        // Any case, and false or no (REVIEW-1336 nit 2).
        for off in ["OFF", "Off", "false", "FALSE", " False ", "no", "NO", "No"] {
            assert!(!parse_wanted(Some(off)), "{off}");
        }
        for on in ["yes", "true", "ON", "2", "offish", "nope"] {
            assert!(parse_wanted(Some(on)), "{on}");
        }
    }

    thread_local! {
        /// This thread's sections opened (their kinds) and ended, by the stand-in hooks below.
        static OPENED: RefCell<Vec<Pass>> = const { RefCell::new(Vec::new()) };
        static CLOSED: Cell<u32> = const { Cell::new(0) };
        /// The stand-in layer refuses every section on this thread: on every thread but one whose
        /// test made its engine with [`engine`], so another module's test whose halves or passes reach
        /// these hooks (the process's first install wins) opens none whatever `NV_NATIVE_DRAW`
        /// says.
        static REFUSE: Cell<bool> = const { Cell::new(true) };
    }

    /// A direct write that never takes a call.
    const NONE: Direct = Direct {
        render_state: |_, _, _, _| false,
        stage_state: |_, _, _, _, _| false,
        sampler_state: |_, _, _, _, _| false,
        texture: |_, _, _, _| false,
        stream_source: |_, _, _, _, _, _| false,
        binding: |_, _, _, _| false,
        constants: |_, _, _, _, _, _| false,
        draw: |_, _, _, _, _| false,
        draw_indexed: |_, _, _, _, _, _, _, _| false,
        transform: |_, _, _, _| false,
    };

    /// A platform layer that counts this thread's sections (nothing in this crate's tests installs
    /// the real one, and nothing else here opens a section).
    static STAND_IN: Hooks = Hooks {
        open: |_, pass, _| {
            if REFUSE.with(Cell::get) {
                return false;
            }
            OPENED.with(|o| o.borrow_mut().push(pass));
            true
        },
        close: |_| CLOSED.with(|c| c.set(c.get() + 1)),
        own: |_| None,
        entry: |_, _, _, _| 0,
        direct: NONE,
        check: NONE,
        resources: Resources {
            on: |_| true,
            // A native object: a table at 0x9100 whose first slot is the trap code 0x9200.
            create_shader: |e, _, pixel, _, out| {
                let object = 0x9000 + 8 * u32::from(pixel);
                e.mem.set_u32(object, 0x9100);
                e.mem.set_u32(object + 4, 1);
                e.mem.set_u32(out, object);
                0
            },
            create_declaration: |e, _, _, out| {
                e.mem.set_u32(0x9010, 0x9100);
                e.mem.set_u32(0x9014, 1);
                e.mem.set_u32(out, 0x9010);
                0
            },
            add_ref: |e, object| {
                let n = e.mem.u32(object + 4) + 1;
                e.mem.set_u32(object + 4, n);
                n
            },
            release: |e, object| {
                let n = e.mem.u32(object + 4) - 1;
                e.mem.set_u32(object + 4, n);
                n
            },
            // A native buffer at 0x9020 (vertex) or 0x9028 (index), its bytes at 0x9800.
            create_buffer: |e, _, b, out| {
                let object = 0x9020 + 8 * u32::from(b.index);
                e.mem.set_u32(object, 0x9100);
                e.mem.set_u32(object + 4, b.length);
                e.mem.set_u32(out, object);
                0
            },
            lock: |e, buffer, offset, size, out, flags| {
                e.mem.set_u32(out, 0x9800 + offset);
                33 + u32::from(buffer == 0x9028) + size + flags
            },
            unlock: |_, buffer| 44 + u32::from(buffer == 0x9028),
            buffer_desc: |e, buffer, out| {
                e.mem.set_u32(out, e.mem.u32(buffer + 4));
                55
            },
            slot_own: |_, _, _| true,
            // A native texture at 0x9030 (plain) or 0x9038 (cube); each call answers 100 + its own
            // number, the level written for `Level`.
            create_texture: |e, _, t, out| {
                let object = 0x9030 + 8 * u32::from(t.cube);
                e.mem.set_u32(object, 0x9100);
                e.mem.set_u32(object + 4, t.width);
                e.mem.set_u32(out, object);
                u32::from(t.cube)
            },
            texture: |e, call| match call {
                TextureCall::Type { .. } => 100,
                TextureCall::SetLod { lod, .. } => 101 + lod,
                TextureCall::LevelCount { .. } => 102,
                TextureCall::LevelDesc { level, .. } => 103 + level,
                TextureCall::Level { face, out, .. } => {
                    e.mem.set_u32(out, 0x9040);
                    104 + face
                }
                TextureCall::Lock {
                    face, level, flags, ..
                } => 105 + face + level + flags,
                TextureCall::Unlock { face, .. } => 106 + face,
                TextureCall::SurfaceDesc { .. } => 107,
                TextureCall::SurfaceLock { flags, .. } => 108 + flags,
                TextureCall::SurfaceUnlock { .. } => 109,
            },
            trap_code: 0x9200,
        },
    };

    /// A fresh engine with the stand-in layer, this thread's counts cleared.
    fn engine() -> Engine {
        install(&STAND_IN);
        OPENED.with(|o| o.borrow_mut().clear());
        CLOSED.with(|c| c.set(0));
        REFUSE.with(|r| r.set(false));
        Engine::new()
    }

    fn opened() -> Vec<Pass> {
        OPENED.with(|o| o.borrow().clone())
    }

    #[test]
    fn a_pass_is_a_section_of_its_kind_ended_with_it() {
        let mut e = engine();
        assert_eq!(pass_now(), None);
        let r = pass_for_tests(&mut e, Pass::ShadowMaps, |_| {
            assert!(in_section(), "inside the pass's section");
            assert_eq!(pass_now(), Some(Pass::ShadowMaps));
            assert_eq!(CLOSED.with(Cell::get), 0);
            7
        });
        assert_eq!(r, 7, "the pass's answer");
        assert_eq!(opened(), vec![Pass::ShadowMaps]);
        assert_eq!(CLOSED.with(Cell::get), 1, "ended with the pass");
        assert!(!in_section());
        assert_eq!(pass_now(), None);
        // The water: a section of its own kind.
        pass_for_tests(&mut e, Pass::Water, |_| assert!(in_section()));
        assert_eq!(opened(), vec![Pass::ShadowMaps, Pass::Water]);
        assert_eq!(CLOSED.with(Cell::get), 2);
    }

    #[test]
    fn a_pass_inside_a_section_opens_none_and_ends_none() {
        let mut e = engine();
        let half = Section::open(&mut e);
        assert!(in_section());
        pass_for_tests(&mut e, Pass::Water, |e| {
            assert!(in_section(), "the half's section takes the pass's calls");
            assert_eq!(pass_now(), Some(Pass::Water));
            // A pass inside that one: still the half's section; its own pass put back after.
            pass_for_tests(e, Pass::ShadowMaps, |_| {
                assert_eq!(pass_now(), Some(Pass::ShadowMaps));
            });
            assert_eq!(pass_now(), Some(Pass::Water));
        });
        assert!(in_section(), "the half's section still open after the pass");
        assert_eq!(CLOSED.with(Cell::get), 0);
        half.end(&mut e);
        assert_eq!(opened(), vec![Pass::Half], "no section of the passes");
        assert_eq!(CLOSED.with(Cell::get), 1);
        assert_eq!(pass_now(), None);
    }

    #[test]
    fn a_refused_pass_runs_without_a_section() {
        let mut e = engine();
        REFUSE.with(|r| r.set(true));
        let mut ran = false;
        pass_for_tests(&mut e, Pass::ShadowMaps, |_| {
            ran = true;
            assert!(!in_section());
            assert_eq!(pass_now(), Some(Pass::ShadowMaps));
        });
        assert!(ran);
        assert!(opened().is_empty());
        assert_eq!(CLOSED.with(Cell::get), 0, "nothing to end");
    }

    #[test]
    fn a_pass_that_panics_leaves_no_section_or_pass_behind() {
        let mut e = engine();
        let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            pass_for_tests::<()>(&mut e, Pass::ShadowMaps, |_| panic!("in the pass"))
        }));
        assert!(r.is_err());
        assert!(!in_section(), "the guard's drop left the section");
        assert_eq!(pass_now(), None);
        // The layer's next open ends the section a panic left open (its own rule); none ended here.
        assert_eq!(CLOSED.with(Cell::get), 0);
    }

    #[test]
    fn a_pass_without_native_draw_is_its_body_alone() {
        // `NV_NATIVE_DRAW=0`.
        wanted_for_tests(Some(false));
        let mut e = engine();
        pass(&mut e, Pass::Water, |_| {
            assert!(!in_section());
            assert_eq!(pass_now(), Some(Pass::Water));
        });
        assert!(opened().is_empty());
        assert_eq!(pass_now(), None);
        wanted_for_tests(None);
    }

    /// The first person and the extra scenes (PR 2.2): each a section of its own kind; the scenes
    /// the first person draws (the rendered menu's, the first-person node's, the overlay's) are
    /// the first person's section, each its own pass while it runs.
    #[test]
    fn the_first_person_and_an_extra_scene_are_sections_of_their_kinds() {
        let mut e = engine();
        assert_eq!(
            [Pass::FirstPerson.index(), Pass::Scene.index()],
            [3, 4],
            "each its place in a table of the kinds"
        );
        pass_for_tests(&mut e, Pass::FirstPerson, |e| {
            assert!(in_section());
            assert_eq!(pass_now(), Some(Pass::FirstPerson));
            for _ in 0..3 {
                pass_for_tests(e, Pass::Scene, |_| {
                    assert!(in_section(), "the first person's section");
                    assert_eq!(pass_now(), Some(Pass::Scene));
                });
                assert_eq!(pass_now(), Some(Pass::FirstPerson));
            }
            assert_eq!(CLOSED.with(Cell::get), 0, "no scene ended a section");
        });
        assert_eq!(opened(), vec![Pass::FirstPerson], "the scenes opened none");
        assert_eq!(CLOSED.with(Cell::get), 1);
        // A scene on its own (a 3D menu's, JIP's rendered texture): a section of its own kind.
        pass_for_tests(&mut e, Pass::Scene, |_| assert!(in_section()));
        assert_eq!(opened(), vec![Pass::FirstPerson, Pass::Scene]);
        assert_eq!(CLOSED.with(Cell::get), 2);
        assert_eq!(pass_now(), None);
    }

    /// A pass on a thread other than the main one opens no section (the device's section is the
    /// main thread's), but it is still that thread's pass.
    #[test]
    fn a_pass_off_the_main_thread_opens_none() {
        let mut e = engine();
        e.kernel.threads.current = 1;
        let mut ran = false;
        pass_for_tests(&mut e, Pass::Scene, |_| {
            ran = true;
            assert!(!in_section());
            assert_eq!(pass_now(), Some(Pass::Scene));
        });
        assert!(ran);
        assert!(opened().is_empty(), "no section off the main thread");
        e.kernel.threads.current = 0;
        pass_for_tests(&mut e, Pass::Scene, |_| assert!(in_section()));
        assert_eq!(opened(), vec![Pass::Scene], "the main thread's");
    }

    /// PR 3.2: the interface is a section on another thread too (the loading screen's thread draws
    /// it while main loads); the scenes it draws are its section; any other kind there opens none.
    #[test]
    fn the_interface_off_the_main_thread_is_a_section() {
        let mut e = engine();
        e.kernel.threads.current = 2;
        assert!(off_main(Pass::Interface));
        pass_for_tests(&mut e, Pass::Interface, |e| {
            assert!(in_section());
            pass_for_tests(e, Pass::Scene, |_| {
                assert!(in_section(), "the interface's section");
            });
        });
        assert_eq!(opened(), vec![Pass::Interface]);
        assert_eq!(CLOSED.with(Cell::get), 1);
        for pass in [
            Pass::Half,
            Pass::ShadowMaps,
            Pass::Water,
            Pass::FirstPerson,
            Pass::Scene,
            Pass::ImageSpace,
            Pass::Menu,
            Pass::Movie,
            Pass::Frame,
        ] {
            assert!(!off_main(pass), "{pass:?}");
            pass_for_tests(&mut e, pass, |_| assert!(!in_section(), "{pass:?}"));
        }
        assert_eq!(opened(), vec![Pass::Interface], "no other kind off main");
        e.kernel.threads.current = 0;
    }

    /// REVIEW-1282 nit 1: with the drawing thread on for the run, a pass opens no section (the
    /// drawing thread keeps state of its own around the device calls) and turns no direct calls on;
    /// another run's drawing thread changes nothing for this run's passes.
    #[test]
    fn a_pass_with_the_drawing_thread_on_opens_none() {
        let mut e = engine();
        let hooks = crate::draw_thread::testing::hooks_finishing_with(|_| {});
        crate::draw_thread::turn_on(&e, hooks);
        let mut ran = false;
        pass_for_tests(&mut e, Pass::ShadowMaps, |_| {
            ran = true;
            assert!(!in_section());
            assert!(!crate::real_threads::direct_on_here());
            assert_eq!(pass_now(), Some(Pass::ShadowMaps));
        });
        assert!(ran, "the body ran");
        assert!(opened().is_empty(), "no section with the drawing thread on");
        // Another run (its own kernel) with the drawing thread off: its pass is a section.
        let mut other = Engine::new();
        pass_for_tests(&mut other, Pass::Water, |_| assert!(in_section()));
        assert_eq!(opened(), vec![Pass::Water], "the other run's");
        crate::draw_thread::turn_off(&mut e);
        pass_for_tests(&mut e, Pass::ShadowMaps, |_| assert!(in_section()));
        assert_eq!(opened(), vec![Pass::Water, Pass::ShadowMaps], "off again");
    }

    /// REVIEW-1282 nit 1: a pass's section turns the direct calls on (the device entry writes the
    /// typed draw code's calls straight in, holding the device lock as a half does) for the pass
    /// alone: off again after it, after a pass that panics, and never for a refused pass or one
    /// inside another section (the outer turned them on).
    #[test]
    fn a_pass_s_section_turns_the_direct_calls_on_while_it_runs() {
        crate::real_threads::force_direct_for_tests();
        let mut e = engine();
        assert!(!crate::real_threads::direct_on_here());
        pass_for_tests(&mut e, Pass::FirstPerson, |e| {
            assert!(in_section());
            assert!(crate::real_threads::direct_on_here(), "on in the section");
            pass_for_tests(e, Pass::Scene, |_| {
                assert!(crate::real_threads::direct_on_here(), "still the outer's");
            });
            assert!(
                crate::real_threads::direct_on_here(),
                "the scene left them on"
            );
        });
        assert!(!crate::real_threads::direct_on_here(), "off after the pass");
        let mut on = false;
        let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            pass_for_tests::<()>(&mut e, Pass::Scene, |_| {
                on = crate::real_threads::direct_on_here();
                panic!("in the pass")
            })
        }));
        assert!(r.is_err());
        assert!(on, "on in the pass that panicked");
        assert!(!crate::real_threads::direct_on_here(), "off after a panic");
        REFUSE.with(|r| r.set(true));
        pass_for_tests(&mut e, Pass::Scene, |_| {
            assert!(!crate::real_threads::direct_on_here(), "a refused pass")
        });
    }

    /// The image space and the 3D menus (PR 3.1): each a section of its own kind. A 3D menu's
    /// scene and screen effect are its section (each their own pass while they run); the effects
    /// of the scene's chain are the chain's section; an effect drawn inside a world-draw half or
    /// another pass (the water's refraction copy, a shadow map's blur, the first person's menu) is
    /// that section's.
    #[test]
    fn the_image_space_and_a_3d_menu_are_sections_of_their_kinds() {
        let mut e = engine();
        assert_eq!(
            [Pass::ImageSpace.index(), Pass::Menu.index()],
            [5, 6],
            "each its place in a table of the kinds"
        );
        // A 3D menu: its target and clear, its scene, its screen effect.
        pass_for_tests(&mut e, Pass::Menu, |e| {
            assert!(in_section());
            assert_eq!(pass_now(), Some(Pass::Menu));
            pass_for_tests(e, Pass::Scene, |_| {
                assert_eq!(pass_now(), Some(Pass::Scene));
            });
            pass_for_tests(e, Pass::ImageSpace, |_| {
                assert!(in_section(), "the menu's section");
                assert_eq!(pass_now(), Some(Pass::ImageSpace));
            });
            assert_eq!(pass_now(), Some(Pass::Menu));
            assert_eq!(CLOSED.with(Cell::get), 0, "neither ended a section");
        });
        assert_eq!(
            opened(),
            vec![Pass::Menu],
            "its scene and effect opened none"
        );
        assert_eq!(CLOSED.with(Cell::get), 1);
        // The scene's chain: one section, its effects inside it.
        pass_for_tests(&mut e, Pass::ImageSpace, |e| {
            for _ in 0..3 {
                pass_for_tests(e, Pass::ImageSpace, |_| assert!(in_section()));
            }
        });
        assert_eq!(opened(), vec![Pass::Menu, Pass::ImageSpace]);
        assert_eq!(CLOSED.with(Cell::get), 2);
        // An effect inside a half (the water surface's refraction copy) or the first person: theirs.
        let half = Section::open(&mut e);
        pass_for_tests(&mut e, Pass::ImageSpace, |_| assert!(in_section()));
        half.end(&mut e);
        pass_for_tests(&mut e, Pass::FirstPerson, |e| {
            pass_for_tests(e, Pass::Menu, |e| {
                pass_for_tests(e, Pass::ImageSpace, |_| assert!(in_section()));
            });
        });
        assert_eq!(
            opened(),
            vec![Pass::Menu, Pass::ImageSpace, Pass::Half, Pass::FirstPerson]
        );
        assert_eq!(CLOSED.with(Cell::get), 4);
        assert_eq!(pass_now(), None);
    }

    /// The interface, a movie's frame and the frame's own calls (PR 3.2): each a section of its own
    /// kind. The interface's menus' scenes (extra scenes) and a 3D menu it draws are its section;
    /// the frame's own calls between two passes open a section each time.
    #[test]
    fn the_interface_a_movie_and_the_frame_s_own_calls_are_sections_of_their_kinds() {
        let mut e = engine();
        assert_eq!(Pass::KINDS, 10);
        assert_eq!(
            [
                Pass::Interface.index(),
                Pass::Movie.index(),
                Pass::Frame.index()
            ],
            [7, 8, 9],
            "each its place in a table of the kinds"
        );
        pass_for_tests(&mut e, Pass::Interface, |e| {
            assert!(in_section());
            assert_eq!(pass_now(), Some(Pass::Interface));
            for _ in 0..2 {
                pass_for_tests(e, Pass::Scene, |_| {
                    assert!(in_section(), "the interface's section");
                    assert_eq!(pass_now(), Some(Pass::Scene));
                });
            }
            pass_for_tests(e, Pass::Menu, |_| assert!(in_section()));
            assert_eq!(pass_now(), Some(Pass::Interface));
            assert_eq!(
                CLOSED.with(Cell::get),
                0,
                "no scene or menu ended a section"
            );
        });
        assert_eq!(opened(), vec![Pass::Interface], "its scenes opened none");
        pass_for_tests(&mut e, Pass::Movie, |_| {
            assert!(in_section());
            assert_eq!(pass_now(), Some(Pass::Movie));
        });
        // The margins' scissor before the world, then the side bars after the interface.
        pass_for_tests(&mut e, Pass::Frame, |_| assert!(in_section()));
        pass_for_tests(&mut e, Pass::Interface, |_| {});
        pass_for_tests(&mut e, Pass::Frame, |_| assert!(in_section()));
        assert_eq!(
            opened(),
            vec![
                Pass::Interface,
                Pass::Movie,
                Pass::Frame,
                Pass::Interface,
                Pass::Frame
            ]
        );
        assert_eq!(CLOSED.with(Cell::get), 5);
        assert_eq!(pass_now(), None);
    }

    /// Stage 4, PR 4.1: with the resources on, a shader or declaration is made through the layer (no
    /// device slot) and a native object is counted by the layer; any other object keeps its own
    /// slots, and off nothing is made here (the caller goes the old way).
    #[test]
    fn shaders_and_declarations_are_made_natively_when_on() {
        let mut e = engine();
        e.map(0x9000, 0x1000);
        // An object of the old kind: its `AddRef` answers 11, its `Release` 22.
        e.put_vtable(0x9400, &[0, 0x9500, 0x9504]);
        e.register(0x9500, |_, _| crate::abi::RetVal::into_ret(11u32));
        e.register(0x9504, |_, _| crate::abi::RetVal::into_ret(22u32));
        let other = 0x9300;
        e.mem.set_u32(other, 0x9400);
        // The native objects' table: its first slot the trap code.
        e.mem.set_u32(0x9100, 0x9200);
        resources_for_tests(Some(false));
        assert!(!resources_on(&e));
        assert_eq!(create_shader(&mut e, 1, false, 0x9800, 0x9900), None);
        assert_eq!(create_declaration(&mut e, 1, 0x9800, 0x9904), None);
        assert_eq!(e.mem.u32(0x9900), 0, "nothing made off");
        resources_for_tests(Some(true));
        assert!(resources_on(&e));
        assert_eq!(create_shader(&mut e, 1, false, 0x9800, 0x9900), Some(0));
        assert_eq!(create_shader(&mut e, 1, true, 0x9800, 0x9908), Some(0));
        assert_eq!(create_declaration(&mut e, 1, 0x9800, 0x9904), Some(0));
        let made = [0x9900, 0x9908, 0x9904].map(|out| e.mem.u32(out));
        assert_eq!(made, [0x9000, 0x9008, 0x9010]);
        for object in made {
            assert!(is_native(&e, object));
            assert_eq!(add_ref(&mut e, object).u32(), 2, "the layer's count");
            assert_eq!(release(&mut e, object).u32(), 1);
        }
        assert!(!is_native(&e, other));
        assert!(!is_native(&e, 0));
        assert_eq!(add_ref(&mut e, other).u32(), 11, "its own slot");
        assert_eq!(release(&mut e, other).u32(), 22, "its own slot");
        resources_for_tests(None);
    }

    /// Stage 4, PR 4.2: with the resources on, a vertex or index buffer is made through the layer and
    /// a native one is locked, unlocked, described and counted by the layer; any other buffer keeps
    /// its own slots (11 `Lock`, 12 `Unlock`, 13 `GetDesc`), and off nothing is made here.
    #[test]
    fn buffers_are_made_locked_and_counted_natively_when_on() {
        let mut e = engine();
        e.map(0x9000, 0x1000);
        // A buffer of the old kind: its own slots answer 11, 22 (counts), 66, 77, 88.
        e.put_vtable(
            0x9400,
            &[
                0, 0x9500, 0x9504, 0, 0, 0, 0, 0, 0, 0, 0, 0x9508, 0x950c, 0x9510,
            ],
        );
        e.register(0x9500, |_, _| crate::abi::RetVal::into_ret(11u32));
        e.register(0x9504, |_, _| crate::abi::RetVal::into_ret(22u32));
        e.register(0x9508, |_, a| {
            crate::abi::RetVal::into_ret(66 + a[1] + a[4])
        });
        e.register(0x950c, |_, _| crate::abi::RetVal::into_ret(77u32));
        e.register(0x9510, |e, a| {
            e.mem.set_u32(a[1], 0x99);
            crate::abi::RetVal::into_ret(88u32)
        });
        let other = 0x9300;
        e.mem.set_u32(other, 0x9400);
        e.mem.set_u32(0x9100, 0x9200);
        let vb = NewBuffer {
            index: false,
            length: 0x40,
            usage: 0x208,
            format: 0x142,
            pool: 0,
            shared: 0,
        };
        resources_for_tests(Some(false));
        assert_eq!(create_buffer(&mut e, 1, vb, 0x9900), None);
        assert_eq!(e.mem.u32(0x9900), 0, "nothing made off");
        resources_for_tests(Some(true));
        assert_eq!(create_buffer(&mut e, 1, vb, 0x9900), Some(0));
        let ib = NewBuffer {
            index: true,
            length: 0x20,
            format: 101,
            ..vb
        };
        assert_eq!(create_buffer(&mut e, 1, ib, 0x9904), Some(0));
        let made = [0x9900, 0x9904].map(|out| e.mem.u32(out));
        assert_eq!(made, [0x9020, 0x9028]);
        for (k, buffer) in made.into_iter().enumerate() {
            let k = k as u32;
            assert!(is_native(&e, buffer));
            assert_eq!(
                lock(&mut e, buffer, 8, 4, 0x9908, 0x2000).u32(),
                33 + k + 4 + 0x2000
            );
            assert_eq!(e.mem.u32(0x9908), 0x9808, "the layer's lock");
            assert_eq!(unlock(&mut e, buffer).u32(), 44 + k);
            assert_eq!(buffer_desc(&mut e, buffer, 0x990c).u32(), 55);
            assert_eq!(e.mem.u32(0x990c), [0x40, 0x20][k as usize]);
            assert_eq!(add_ref(&mut e, buffer).u32(), [0x41, 0x21][k as usize]);
            assert_eq!(release(&mut e, buffer).u32(), [0x40, 0x20][k as usize]);
        }
        assert!(!is_native(&e, other));
        assert_eq!(
            lock(&mut e, other, 8, 4, 0x9908, 0x1000).u32(),
            66 + 8 + 0x1000
        );
        assert_eq!(unlock(&mut e, other).u32(), 77, "its own slot");
        assert_eq!(buffer_desc(&mut e, other, 0x990c).u32(), 88);
        assert_eq!(e.mem.u32(0x990c), 0x99, "its own slot's description");
        resources_for_tests(None);
    }

    /// Stage 4, PR 4.3: a texture is made natively only with native textures on (here the test's
    /// own switch, which the resources' carries) and when it is not drawn into; a native one's and its level's calls go to the layer with their words, any other
    /// texture's and level's to its own slot, cube calls with their face first.
    #[test]
    fn textures_are_made_and_asked_natively_when_on() {
        let mut e = engine();
        e.map(0x9000, 0x1000);
        // A texture of the old kind (also standing for a level): its slots answer their offset
        // plus the sum of their words.
        macro_rules! answers {
            ($($s:literal),*) => {
                [$(($s, (|_: &mut Engine, a: &[u32]| -> crate::abi::Ret {
                    crate::abi::RetVal::into_ret($s + a[1..].iter().sum::<u32>())
                }) as crate::abi::AbiFn)),*]
            };
        }
        let slots: [(u32, crate::abi::AbiFn); 9] =
            answers!(0x28, 0x2c, 0x30, 0x34, 0x38, 0x44, 0x48, 0x4c, 0x50);
        let mut table = [0u32; 21];
        for (i, (s, f)) in slots.into_iter().enumerate() {
            table[s as usize / 4] = 0x9600 + 4 * i as u32;
            e.register(0x9600 + 4 * i as u32, f);
        }
        e.put_vtable(0x9400, &table);
        let other = 0x9300;
        e.mem.set_u32(other, 0x9400);
        e.mem.set_u32(0x9100, 0x9200);
        e.mem.set_u32(0x9040, 0x9100);
        let plain = NewTexture {
            cube: false,
            width: 0x40,
            height: 0x20,
            levels: 0,
            usage: 0,
            format: 0x15,
            pool: 1,
            shared: 0,
        };
        resources_for_tests(Some(false));
        assert_eq!(create_texture(&mut e, 1, plain, 0x9900), None);
        resources_for_tests(Some(true));
        for usage in [1, 2] {
            let target = NewTexture { usage, ..plain };
            assert_eq!(
                create_texture(&mut e, 1, target, 0x9900),
                None,
                "drawn into: PR 4.4's"
            );
        }
        assert_eq!(e.mem.u32(0x9900), 0, "nothing made");
        assert_eq!(create_texture(&mut e, 1, plain, 0x9900), Some(0));
        let cube = NewTexture {
            cube: true,
            ..plain
        };
        assert_eq!(make_texture(&mut e, 1, cube, 0x9904).u32(), 1);
        let [t, c] = [0x9900, 0x9904].map(|out| e.mem.u32(out));
        assert_eq!([t, c], [0x9030, 0x9038]);
        assert!(is_native(&e, t) && is_native(&e, c));
        assert_eq!(texture_type(&mut e, t).u32(), 100);
        assert_eq!(set_lod(&mut e, t, 2).u32(), 103);
        assert_eq!(level_count(&mut e, t).u32(), 102);
        assert_eq!(level_desc(&mut e, t, 3, 0x9908).u32(), 106);
        assert_eq!(surface_level(&mut e, t, 1, 0x990c).u32(), 104);
        assert_eq!(cube_surface(&mut e, c, 4, 1, 0x990c).u32(), 108);
        let level = e.mem.u32(0x990c);
        assert_eq!(level, 0x9040);
        assert_eq!(
            lock_rect(&mut e, t, 2, 0x9910, 0, 0x10).u32(),
            105 + 2 + 0x10
        );
        assert_eq!(
            cube_lock_rect(&mut e, c, 3, 2, 0x9910, 0, 0x10).u32(),
            105 + 3 + 2 + 0x10
        );
        assert_eq!(unlock_rect(&mut e, t, 2).u32(), 106);
        assert_eq!(cube_unlock_rect(&mut e, c, 5, 2).u32(), 111);
        assert_eq!(surface_desc(&mut e, level, 0x9908).u32(), 107);
        assert_eq!(
            surface_lock(&mut e, level, 0x9910, 0, 0x20).u32(),
            108 + 0x20
        );
        assert_eq!(surface_unlock(&mut e, level).u32(), 109);
        // Another texture or level: its own slots, with the call's words.
        assert!(!is_native(&e, other));
        assert_eq!(texture_type(&mut e, other).u32(), 0x28);
        assert_eq!(set_lod(&mut e, other, 2).u32(), 0x2c + 2);
        assert_eq!(level_count(&mut e, other).u32(), 0x34);
        assert_eq!(level_desc(&mut e, other, 3, 0x10).u32(), 0x44 + 3 + 0x10);
        assert_eq!(surface_level(&mut e, other, 1, 0x10).u32(), 0x48 + 1 + 0x10);
        assert_eq!(
            cube_surface(&mut e, other, 4, 1, 0x10).u32(),
            0x48 + 4 + 1 + 0x10
        );
        assert_eq!(
            lock_rect(&mut e, other, 2, 0x10, 0x20, 0x40).u32(),
            0x4c + 0x72
        );
        assert_eq!(
            cube_lock_rect(&mut e, other, 3, 2, 0x10, 0x20, 0x40).u32(),
            0x4c + 0x75
        );
        assert_eq!(unlock_rect(&mut e, other, 2).u32(), 0x50 + 2);
        assert_eq!(cube_unlock_rect(&mut e, other, 5, 2).u32(), 0x50 + 7);
        assert_eq!(surface_desc(&mut e, other, 0x10).u32(), 0x30 + 0x10);
        assert_eq!(
            surface_lock(&mut e, other, 0x10, 0x20, 0x40).u32(),
            0x34 + 0x70
        );
        assert_eq!(surface_unlock(&mut e, other).u32(), 0x38);
        resources_for_tests(None);
    }
}
