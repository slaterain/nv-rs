//! Stage 4, PR 4.3 (DESIGN F): the game's textures made natively. With native textures on
//! (`engine_core::native_draw::textures_on`: `NV_NATIVE_TEXTURES`, off by default, and the native
//! resources: `NV_NATIVE_DRAW`, wgpu alone drawing, the stream not recorded) a plain or cube
//! texture (not one drawn into: render targets and depth are PR 4.4's) is
//! made by the layer ([`create`]: the same model texture, levels, memory and `CreateTexture` or
//! `CreateCubeTexture` command as the device's slot, which the D3DX loader and the game's texture
//! data called) and the game's code asks it and its levels what it asks through the layer
//! ([`call`]: the model's own functions, under the device lock, no vtable read, no call by
//! address). Its table and its levels' are trapping ones on the layer's page
//! (`d3d9resource::NATIVE_TABLE`): a call through the old interface is named (the run stops with
//! `NV_NATIVE_DRAW_CHECK` and in this crate's tests; otherwise each caller is named once and the
//! call goes on as the old slot's). Their first four slots are the shared ones of
//! `d3d9resource::NATIVE_CODE`, so the layer's one test of a native object (its table's first word)
//! covers them. The tables' own code (`NATIVE_TEXTURE_CODE` to `NATIVE_LEVEL_CODE` + 0x80) is in
//! the layer's device ranges (`d3d9::DEVICE_CALLS`), so with real threads a trap takes the device
//! lock, not the kernel lock (REVIEW-1371 medium 1).

use super::super::d3d9resource::{self as res, NATIVE_TABLE};
use super::{
    cube_get_surface, cube_lock_rect, cube_unlock_rect, fwd_create_cube_texture,
    fwd_create_texture, fwd_texture_set_lod, surface_add_ref, surface_get_container,
    surface_get_desc, surface_get_device, surface_get_type, surface_lock_rect,
    surface_query_interface, surface_release, surface_unlock_rect, texture_add_ref,
    texture_get_device, texture_get_level_count, texture_get_level_desc, texture_get_lod,
    texture_get_priority, texture_get_surface_level, texture_lock_rect, texture_query_interface,
    texture_release, texture_set_priority, texture_unlock_rect, CODE_BASE, CUBE_CODE,
    D3DRTYPE_CUBETEXTURE, D3DRTYPE_TEXTURE, D3D_OK, SURFACE_CODE, SURFACE_SLOTS, TEXTURE_CODE,
    TEXTURE_SLOTS,
};
use crate::{Engine, Ptr};
use engine_core::native_draw::{NewTexture, TextureCall};

/// The native kinds' places in the layer's counts (`d3d9resource::NATIVE_KIND_NAMES`).
pub(crate) const KIND_TEXTURE: usize = 5;
pub(crate) const KIND_CUBE: usize = 6;

/// The code of the trapping tables' own slots: a native texture's (4 to 21, and a cube texture's 4
/// to 17), a native cube texture's (18 to 21, which take a face) and a native texture's level's (4
/// to 16). Slots 0 to 3 are `d3d9resource::NATIVE_CODE`'s, shared by every native object.
pub const NATIVE_TEXTURE_CODE: u32 = CODE_BASE + 0x0b00;
pub const NATIVE_CUBE_CODE: u32 = CODE_BASE + 0x0b80;
pub const NATIVE_LEVEL_CODE: u32 = CODE_BASE + 0x0c00;
/// The trapping tables, on the layer's page outside the heap (`d3d9resource::NATIVE_TABLE`, whose
/// first 14 words are the shaders', declarations' and buffers'): filled with the page.
pub const NATIVE_TEXTURE_TABLE: u32 = NATIVE_TABLE + 0x100;
pub const NATIVE_CUBE_TABLE: u32 = NATIVE_TABLE + 0x200;
pub const NATIVE_LEVEL_TABLE: u32 = NATIVE_TABLE + 0x300;

/// A native texture's kind, as its table names it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Native {
    Texture,
    Cube,
    /// A native texture's level (its surface): its count is its texture's.
    Level,
}

impl Native {
    /// For the log.
    pub(crate) fn name(self) -> &'static str {
        match self {
            Native::Texture => "texture",
            Native::Cube => "cube texture",
            Native::Level => "texture's level",
        }
    }

    /// The interface's slots, by name.
    pub(crate) fn slots(self) -> &'static [&'static str] {
        match self {
            Native::Texture | Native::Cube => &TEXTURE_SLOTS,
            Native::Level => &SURFACE_SLOTS,
        }
    }

    /// Whether the old object provided `slot` (its table had a function there): the others stop the
    /// run as the old one's open slot did.
    pub(crate) fn provided(self, slot: usize) -> bool {
        match self {
            Native::Texture | Native::Cube => matches!(slot, 0..=3 | 7..=13 | 17..=20),
            Native::Level => matches!(slot, 0..=3 | 10..=14),
        }
    }

    /// The old object's slot code (what a call reached before; the stepped threads' time slice).
    fn old_code(self) -> u32 {
        match self {
            Native::Texture => TEXTURE_CODE,
            Native::Cube => CUBE_CODE,
            Native::Level => SURFACE_CODE,
        }
    }
}

/// `object`'s kind when it is a native texture, cube texture or texture's level, by its table word
/// alone (no look-up); `None` for every other object.
#[inline]
pub(crate) fn native_kind(e: &Engine, object: u32) -> Option<Native> {
    if object == 0 {
        return None;
    }
    match e.mem.u32(object) {
        NATIVE_TEXTURE_TABLE => Some(Native::Texture),
        NATIVE_CUBE_TABLE => Some(Native::Cube),
        NATIVE_LEVEL_TABLE => Some(Native::Level),
        _ => None,
    }
}

/// The device's `CreateTexture` or `CreateCubeTexture` (stage 4, PR 4.3), made natively: as the
/// device's slot makes it (`fwd_create_texture` / `fwd_create_cube_texture`: the same checks and
/// answers, model texture, levels and command), its table and its levels' the trapping ones. The
/// device lock is taken here, as the device entry takes it for the slot (`device_call_guard`,
/// REVIEW-1319 low 3); the stepped threads' time slice is counted at the slot's address.
pub(crate) fn create(e: &mut Engine, device: u32, t: NewTexture, out: u32) -> u32 {
    res::old_call_step(e, device, t.slot());
    let _device = engine_core::real_threads::device_call_guard(e);
    // The trapping page and its traps (made once, with the first resource object of any kind).
    res::register_code(e);
    let (this, to) = (Ptr::new(device), Ptr::new(out));
    let hr = if t.cube {
        fwd_create_cube_texture(
            e, this, t.width, t.levels, t.usage, t.format, t.pool, to, t.shared,
        )
    } else {
        fwd_create_texture(
            e, this, t.width, t.height, t.levels, t.usage, t.format, t.pool, to, t.shared,
        )
    };
    if hr != D3D_OK {
        return hr;
    }
    let texture = e.mem.u32(out);
    let table = if t.cube {
        NATIVE_CUBE_TABLE
    } else {
        NATIVE_TEXTURE_TABLE
    };
    e.mem.set_u32(texture, table);
    let levels = device!(e).device_objects.textures[&texture].levels.clone();
    for level in levels {
        e.mem.set_u32(level, NATIVE_LEVEL_TABLE);
    }
    let r = &mut device!(e).device_objects.resources;
    res::first_native(r);
    if r.native.made[KIND_TEXTURE] + r.native.made[KIND_CUBE] == 0 {
        // Once, at the run's first native texture: the line that tells a run with
        // NV_NATIVE_TEXTURES from one without (REVIEW-1371 low 2).
        eprintln!(
            "NV_NATIVE_TEXTURES (on): the game's textures and cube textures are made for the renderer directly too (no Direct3D 9 device call; their old interface traps)"
        );
    }
    r.native.made[if t.cube { KIND_CUBE } else { KIND_TEXTURE }] += 1;
    D3D_OK
}

/// A native texture's or level's `call` (`engine_core::native_draw::TextureCall`), taken by the
/// layer: the model's own function, the device lock taken here first (as the device entry takes it
/// for the old slot, REVIEW-1319 low 3), the stepped threads' time slice counted at the old slot's
/// address. Inside a section a level lock is a boundary as before (B.10: the model's lock reaches
/// the device state).
pub(crate) fn call(e: &mut Engine, call: TextureCall) -> u32 {
    let _device = engine_core::real_threads::device_call_guard(e);
    let (object, slot) = call_slot(call);
    step(e, object, slot);
    counted(e, call)
}

/// The object a call is made on and its old slot.
fn call_slot(call: TextureCall) -> (u32, u32) {
    match call {
        TextureCall::Type { texture } => (texture, 10),
        TextureCall::SetLod { texture, .. } => (texture, 11),
        TextureCall::LevelCount { texture } => (texture, 13),
        TextureCall::LevelDesc { texture, .. } => (texture, 17),
        TextureCall::Level { texture, .. } => (texture, 18),
        TextureCall::Lock { texture, .. } => (texture, 19),
        TextureCall::Unlock { texture, .. } => (texture, 20),
        TextureCall::SurfaceDesc { surface, .. } => (surface, 12),
        TextureCall::SurfaceLock { surface, .. } => (surface, 13),
        TextureCall::SurfaceUnlock { surface } => (surface, 14),
    }
}

/// The stepped threads' time slice for a native object's old slot `slot` (what the call reached
/// before); nothing with real threads.
#[inline]
fn step(e: &mut Engine, object: u32, slot: u32) {
    if e.slice_hook.is_none() {
        return;
    }
    if let Some(kind) = native_kind(e, object) {
        e.typed_slice_step(kind.old_code() + 4 * slot);
    }
}

/// [`call`]'s work under the device lock, the time slice counted by the caller (a trap's forward:
/// its vtable call counted it, REVIEW-1319 low 2).
fn counted(e: &mut Engine, call: TextureCall) -> u32 {
    let (object, _) = call_slot(call);
    let cube = native_kind(e, object) == Some(Native::Cube);
    let (lock, hr) = match call {
        TextureCall::Type { .. } => (
            false,
            if cube {
                D3DRTYPE_CUBETEXTURE
            } else {
                D3DRTYPE_TEXTURE
            },
        ),
        TextureCall::SetLod { texture, lod } => {
            (false, fwd_texture_set_lod(e, Ptr::new(texture), lod))
        }
        TextureCall::LevelCount { texture } => {
            (false, texture_get_level_count(e, Ptr::new(texture)))
        }
        TextureCall::LevelDesc {
            texture,
            level,
            out,
        } => (
            false,
            texture_get_level_desc(e, Ptr::new(texture), level, Ptr::new(out)),
        ),
        TextureCall::Level {
            texture,
            face,
            level,
            out,
        } => (
            false,
            if cube {
                cube_get_surface(e, Ptr::new(texture), face, level, Ptr::new(out))
            } else {
                texture_get_surface_level(e, Ptr::new(texture), level, Ptr::new(out))
            },
        ),
        TextureCall::Lock {
            texture,
            face,
            level,
            locked,
            rect,
            flags,
        } => {
            let (t, locked, rect) = (Ptr::new(texture), Ptr::new(locked), Ptr::new(rect));
            (
                true,
                if cube {
                    cube_lock_rect(e, t, face, level, locked, rect, flags)
                } else {
                    texture_lock_rect(e, t, level, locked, rect, flags)
                },
            )
        }
        TextureCall::Unlock {
            texture,
            face,
            level,
        } => (
            false,
            if cube {
                cube_unlock_rect(e, Ptr::new(texture), face, level)
            } else {
                texture_unlock_rect(e, Ptr::new(texture), level)
            },
        ),
        TextureCall::SurfaceDesc { surface, out } => {
            (false, surface_get_desc(e, Ptr::new(surface), Ptr::new(out)))
        }
        TextureCall::SurfaceLock {
            surface,
            locked,
            rect,
            flags,
        } => (
            true,
            surface_lock_rect(
                e,
                Ptr::new(surface),
                Ptr::new(locked),
                Ptr::new(rect),
                flags,
            ),
        ),
        TextureCall::SurfaceUnlock { surface } => {
            (false, surface_unlock_rect(e, Ptr::new(surface)))
        }
    };
    let n = res::native_counts(e);
    if lock {
        n.texture_locks += 1;
    } else {
        n.texture_calls += 1;
    }
    hr
}

/// A native texture's or level's count raised (its `AddRef`), as `d3d9resource`'s native objects':
/// `None` when `object` is none of them. The caller holds the device lock; `step` counts the stepped
/// threads' time slice at the old slot (not for a trap's forward).
pub(crate) fn add_ref(e: &mut Engine, object: u32, step_slice: bool) -> Option<u32> {
    let kind = native_kind(e, object)?;
    if step_slice {
        step(e, object, 1);
    }
    res::native_counts(e).add_refs += 1;
    Some(match kind {
        Native::Texture | Native::Cube => texture_add_ref(e, Ptr::new(object)),
        Native::Level => surface_add_ref(e, Ptr::new(object)),
    })
}

/// A native texture's or level's count given back (its `Release`), as [`add_ref`].
pub(crate) fn release(e: &mut Engine, object: u32, step_slice: bool) -> Option<u32> {
    let kind = native_kind(e, object)?;
    if step_slice {
        step(e, object, 2);
    }
    res::native_counts(e).releases += 1;
    Some(match kind {
        Native::Texture | Native::Cube => texture_release(e, Ptr::new(object)),
        Native::Level => surface_release(e, Ptr::new(object)),
    })
}

/// The shared slots 0 and 3 (`QueryInterface`, `GetDevice`) of a native texture or level, after a
/// trap: what the old slot did; `None` when `this` is none of them.
pub(crate) fn query_interface(e: &mut Engine, this: Ptr, iid: u32, out: u32) -> Option<u32> {
    let (iid, out) = (Ptr::new(iid), Ptr::new(out));
    Some(match native_kind(e, this.addr())? {
        Native::Texture => texture_query_interface(e, this, iid, out),
        Native::Cube => super::cube_query_interface(e, this, iid, out),
        Native::Level => surface_query_interface(e, this, iid, out),
    })
}

/// `GetDevice(out)`, as [`query_interface`].
pub(crate) fn get_device(e: &mut Engine, this: Ptr, out: u32) -> Option<u32> {
    Some(match native_kind(e, this.addr())? {
        Native::Texture | Native::Cube => texture_get_device(e, this, Ptr::new(out)),
        Native::Level => surface_get_device(e, this, Ptr::new(out)),
    })
}

/// The traps of the native textures' own slots registered and their tables filled (once, with the
/// trapping page: `d3d9resource::register_code`).
pub(crate) fn register_traps(e: &mut Engine) {
    let texture: [(u32, crate::AbiFn); 18] = [
        (4, crate::entry!(0, trap_texture_4(Ptr) -> u32).1),
        (5, crate::entry!(0, trap_texture_5(Ptr) -> u32).1),
        (6, crate::entry!(0, trap_texture_6(Ptr) -> u32).1),
        (7, crate::entry!(0, trap_set_priority(Ptr, u32) -> u32).1),
        (8, crate::entry!(0, trap_get_priority(Ptr) -> u32).1),
        (9, crate::entry!(0, trap_pre_load(Ptr) -> u32).1),
        (10, crate::entry!(0, trap_get_type(Ptr) -> u32).1),
        (11, crate::entry!(0, trap_set_lod(Ptr, u32) -> u32).1),
        (12, crate::entry!(0, trap_get_lod(Ptr) -> u32).1),
        (13, crate::entry!(0, trap_level_count(Ptr) -> u32).1),
        (14, crate::entry!(0, trap_texture_14(Ptr) -> u32).1),
        (15, crate::entry!(0, trap_texture_15(Ptr) -> u32).1),
        (16, crate::entry!(0, trap_texture_16(Ptr) -> u32).1),
        (
            17,
            crate::entry!(0, trap_level_desc(Ptr, u32, u32) -> u32).1,
        ),
        (
            18,
            crate::entry!(0, trap_surface_level(Ptr, u32, u32) -> u32).1,
        ),
        (
            19,
            crate::entry!(0, trap_lock_rect(Ptr, u32, u32, u32, u32) -> u32).1,
        ),
        (20, crate::entry!(0, trap_unlock_rect(Ptr, u32) -> u32).1),
        (21, crate::entry!(0, trap_texture_21(Ptr) -> u32).1),
    ];
    let cube: [(u32, crate::AbiFn); 4] = [
        (
            18,
            crate::entry!(0, trap_cube_surface(Ptr, u32, u32, u32) -> u32).1,
        ),
        (
            19,
            crate::entry!(0, trap_cube_lock_rect(Ptr, u32, u32, u32, u32, u32) -> u32).1,
        ),
        (
            20,
            crate::entry!(0, trap_cube_unlock_rect(Ptr, u32, u32) -> u32).1,
        ),
        (21, crate::entry!(0, trap_cube_21(Ptr) -> u32).1),
    ];
    let level: [(u32, crate::AbiFn); 13] = [
        (4, crate::entry!(0, trap_level_4(Ptr) -> u32).1),
        (5, crate::entry!(0, trap_level_5(Ptr) -> u32).1),
        (6, crate::entry!(0, trap_level_6(Ptr) -> u32).1),
        (7, crate::entry!(0, trap_level_7(Ptr) -> u32).1),
        (8, crate::entry!(0, trap_level_8(Ptr) -> u32).1),
        (9, crate::entry!(0, trap_level_9(Ptr) -> u32).1),
        (10, crate::entry!(0, trap_level_type(Ptr) -> u32).1),
        (
            11,
            crate::entry!(0, trap_level_container(Ptr, u32, u32) -> u32).1,
        ),
        (12, crate::entry!(0, trap_level_get_desc(Ptr, u32) -> u32).1),
        (
            13,
            crate::entry!(0, trap_level_lock(Ptr, u32, u32, u32) -> u32).1,
        ),
        (14, crate::entry!(0, trap_level_unlock(Ptr) -> u32).1),
        (15, crate::entry!(0, trap_level_15(Ptr) -> u32).1),
        (16, crate::entry!(0, trap_level_16(Ptr) -> u32).1),
    ];
    for (slot, f) in texture {
        e.register(NATIVE_TEXTURE_CODE + 4 * slot, f);
    }
    for (slot, f) in cube {
        e.register(NATIVE_CUBE_CODE + 4 * slot, f);
    }
    for (slot, f) in level {
        e.register(NATIVE_LEVEL_CODE + 4 * slot, f);
    }
    let shared = |slot: u32| res::NATIVE_CODE + 4 * slot;
    for slot in 0..TEXTURE_SLOTS.len() as u32 {
        let (plain, cube) = match slot {
            0..=3 => (shared(slot), shared(slot)),
            18..=21 => (NATIVE_TEXTURE_CODE + 4 * slot, NATIVE_CUBE_CODE + 4 * slot),
            _ => (
                NATIVE_TEXTURE_CODE + 4 * slot,
                NATIVE_TEXTURE_CODE + 4 * slot,
            ),
        };
        e.mem.set_u32(NATIVE_TEXTURE_TABLE + 4 * slot, plain);
        e.mem.set_u32(NATIVE_CUBE_TABLE + 4 * slot, cube);
    }
    for slot in 0..SURFACE_SLOTS.len() as u32 {
        let code = if slot < 4 {
            shared(slot)
        } else {
            NATIVE_LEVEL_CODE + 4 * slot
        };
        e.mem.set_u32(NATIVE_LEVEL_TABLE + 4 * slot, code);
    }
}

/// A trap of a native texture's or level's own slot `slot`, then what the old slot did
/// (`d3d9resource::trap_forward`: the device lock first, no second time-slice step).
fn forward(e: &mut Engine, this: Ptr, slot: usize, f: impl FnOnce(&mut Engine) -> u32) -> u32 {
    res::trap_forward(e, this, slot, f)
}

/// A slot the old object did not provide: the trap stops the run.
fn stop(e: &mut Engine, this: Ptr, slot: usize) -> u32 {
    forward(e, this, slot, |_| unreachable!("not provided"))
}

fn trap_texture_4(e: &mut Engine, this: Ptr) -> u32 {
    stop(e, this, 4)
}

fn trap_texture_5(e: &mut Engine, this: Ptr) -> u32 {
    stop(e, this, 5)
}

fn trap_texture_6(e: &mut Engine, this: Ptr) -> u32 {
    stop(e, this, 6)
}

fn trap_set_priority(e: &mut Engine, this: Ptr, priority: u32) -> u32 {
    forward(e, this, 7, |e| texture_set_priority(e, this, priority))
}

fn trap_get_priority(e: &mut Engine, this: Ptr) -> u32 {
    forward(e, this, 8, |e| texture_get_priority(e, this))
}

fn trap_pre_load(e: &mut Engine, this: Ptr) -> u32 {
    forward(e, this, 9, |_| 0)
}

fn trap_get_type(e: &mut Engine, this: Ptr) -> u32 {
    let call = TextureCall::Type {
        texture: this.addr(),
    };
    forward(e, this, 10, |e| counted(e, call))
}

fn trap_set_lod(e: &mut Engine, this: Ptr, lod: u32) -> u32 {
    let call = TextureCall::SetLod {
        texture: this.addr(),
        lod,
    };
    forward(e, this, 11, |e| counted(e, call))
}

fn trap_get_lod(e: &mut Engine, this: Ptr) -> u32 {
    forward(e, this, 12, |e| texture_get_lod(e, this))
}

fn trap_level_count(e: &mut Engine, this: Ptr) -> u32 {
    let call = TextureCall::LevelCount {
        texture: this.addr(),
    };
    forward(e, this, 13, |e| counted(e, call))
}

fn trap_texture_14(e: &mut Engine, this: Ptr) -> u32 {
    stop(e, this, 14)
}

fn trap_texture_15(e: &mut Engine, this: Ptr) -> u32 {
    stop(e, this, 15)
}

fn trap_texture_16(e: &mut Engine, this: Ptr) -> u32 {
    stop(e, this, 16)
}

fn trap_level_desc(e: &mut Engine, this: Ptr, level: u32, out: u32) -> u32 {
    let call = TextureCall::LevelDesc {
        texture: this.addr(),
        level,
        out,
    };
    forward(e, this, 17, |e| counted(e, call))
}

fn trap_surface_level(e: &mut Engine, this: Ptr, level: u32, out: u32) -> u32 {
    let call = TextureCall::Level {
        texture: this.addr(),
        face: 0,
        level,
        out,
    };
    forward(e, this, 18, |e| counted(e, call))
}

fn trap_lock_rect(
    e: &mut Engine,
    this: Ptr,
    level: u32,
    locked: u32,
    rect: u32,
    flags: u32,
) -> u32 {
    let call = TextureCall::Lock {
        texture: this.addr(),
        face: 0,
        level,
        locked,
        rect,
        flags,
    };
    forward(e, this, 19, |e| counted(e, call))
}

fn trap_unlock_rect(e: &mut Engine, this: Ptr, level: u32) -> u32 {
    let call = TextureCall::Unlock {
        texture: this.addr(),
        face: 0,
        level,
    };
    forward(e, this, 20, |e| counted(e, call))
}

fn trap_texture_21(e: &mut Engine, this: Ptr) -> u32 {
    stop(e, this, 21)
}

fn trap_cube_surface(e: &mut Engine, this: Ptr, face: u32, level: u32, out: u32) -> u32 {
    let call = TextureCall::Level {
        texture: this.addr(),
        face,
        level,
        out,
    };
    forward(e, this, 18, |e| counted(e, call))
}

#[allow(clippy::too_many_arguments)]
fn trap_cube_lock_rect(
    e: &mut Engine,
    this: Ptr,
    face: u32,
    level: u32,
    locked: u32,
    rect: u32,
    flags: u32,
) -> u32 {
    let call = TextureCall::Lock {
        texture: this.addr(),
        face,
        level,
        locked,
        rect,
        flags,
    };
    forward(e, this, 19, |e| counted(e, call))
}

fn trap_cube_unlock_rect(e: &mut Engine, this: Ptr, face: u32, level: u32) -> u32 {
    let call = TextureCall::Unlock {
        texture: this.addr(),
        face,
        level,
    };
    forward(e, this, 20, |e| counted(e, call))
}

fn trap_cube_21(e: &mut Engine, this: Ptr) -> u32 {
    stop(e, this, 21)
}

fn trap_level_4(e: &mut Engine, this: Ptr) -> u32 {
    stop(e, this, 4)
}

fn trap_level_5(e: &mut Engine, this: Ptr) -> u32 {
    stop(e, this, 5)
}

fn trap_level_6(e: &mut Engine, this: Ptr) -> u32 {
    stop(e, this, 6)
}

fn trap_level_7(e: &mut Engine, this: Ptr) -> u32 {
    stop(e, this, 7)
}

fn trap_level_8(e: &mut Engine, this: Ptr) -> u32 {
    stop(e, this, 8)
}

fn trap_level_9(e: &mut Engine, this: Ptr) -> u32 {
    stop(e, this, 9)
}

fn trap_level_type(e: &mut Engine, this: Ptr) -> u32 {
    forward(e, this, 10, |e| surface_get_type(e, this))
}

fn trap_level_container(e: &mut Engine, this: Ptr, iid: u32, out: u32) -> u32 {
    forward(e, this, 11, |e| {
        surface_get_container(e, this, Ptr::new(iid), Ptr::new(out))
    })
}

fn trap_level_get_desc(e: &mut Engine, this: Ptr, out: u32) -> u32 {
    let call = TextureCall::SurfaceDesc {
        surface: this.addr(),
        out,
    };
    forward(e, this, 12, |e| counted(e, call))
}

fn trap_level_lock(e: &mut Engine, this: Ptr, locked: u32, rect: u32, flags: u32) -> u32 {
    let call = TextureCall::SurfaceLock {
        surface: this.addr(),
        locked,
        rect,
        flags,
    };
    forward(e, this, 13, |e| counted(e, call))
}

fn trap_level_unlock(e: &mut Engine, this: Ptr) -> u32 {
    let call = TextureCall::SurfaceUnlock {
        surface: this.addr(),
    };
    forward(e, this, 14, |e| counted(e, call))
}

fn trap_level_15(e: &mut Engine, this: Ptr) -> u32 {
    stop(e, this, 15)
}

fn trap_level_16(e: &mut Engine, this: Ptr) -> u32 {
    stop(e, this, 16)
}
