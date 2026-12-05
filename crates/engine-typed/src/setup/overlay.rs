//! The world frame's smaller passes around the world pass (`00870bd0` calls each once a frame): the
//! offscreen interface target's two overlay draws and their texture group, the player's node drawn
//! into the offscreen target, the refraction normals, the water pass and its accumulation, the
//! interface's render target and its end, and the `Main` object's getters these use (the borrowed
//! texture, the field of view, the interface's byte).
//!
//! The drawing thread's joins stay where the exe's entries are (`draw_thread::finish_at`). The calls
//! into other families and the renderer go by address; the exe's one-load getters are read in place
//! (`004e3270` and `004a0e90`: the image-space manager and the decal object; `0043c4b0` and
//! `004a0ea0`: the renderer and the texture manager; the root, its child and the scene target).

use super::pass::{
    held, player_node, scene_target, scope_close, scope_open, ACCUMULATE_SCENE, IMAGE_SPACE,
    PLAYER, SOURCE_FILE_NAME,
};
use super::world::{child, flag, root, set_flag};
use super::FAMILY;
use crate::{culling, scene, shader};
use engine_core::ptr::Ptr;
use engine_core::typed::leaf;
use engine_core::{args, typed_call, Engine};

/// The interface object (`00705910`), its pointer test (`005585e0`) and `DrawTargetToTexture`
/// (`00800f30`).
const INTERFACE_OBJECT: u32 = 0x0070_5910;
const DRAW_TARGET_TO_TEXTURE: u32 = 0x0080_0f30;
/// The offscreen target's `NiPointer` (`011deb38`) and its assignment (`0066b0d0`).
const TARGET_POINTER: u32 = 0x011d_eb38;
/// The decal object (`011f9508`), the renderer (`011f4748`), the texture manager (`011f91a8`).
const DECAL: u32 = 0x011f_9508;
const RENDERER: u32 = 0x011f_4748;
const TEXTURE_MANAGER: u32 = 0x011f_91a8;
/// The render state's preparation (`00b6b790`), a texture's group (`00b6b260`) and its set
/// (`00b6b8d0(slot, group)`), the shader state's set (`00b98380`) and the draw group's end
/// (`004eced0`).
const PREPARE_STATE: u32 = 0x00b6_b790;
const SET_GROUP: u32 = 0x00b6_b8d0;
const SET_SHADER_STATE: u32 = 0x00b9_8380;
const END_GROUP: u32 = 0x004e_ced0;
/// The colour's constructor (`00414430`, four floats).
const COLOR_CTOR: u32 = 0x0041_4430;
/// The interface mode word (`011f2250`, its +8 read by `0044ddc0`): 4 keeps the field of view.
const INTERFACE_MODE: u32 = 0x011f_2250;

/// The player (`011dea3c`).
#[inline(always)]
fn player(e: &Engine) -> u32 {
    e.mem.u32(PLAYER)
}

/// The interface object (`00705910`).
fn interface(e: &mut Engine) -> u32 {
    e.call(INTERFACE_OBJECT, &args![]).u32()
}

/// Whether the interface object holds a pointer (`005585e0`).
fn interface_holds(e: &mut Engine) -> bool {
    let interface = interface(e);
    typed_call!(
        scene::FAMILY,
        0x0055_85e0,
        scene::frame::held_at_8(e, Ptr::new(interface))
    ) != 0
}

/// `DrawTargetToTexture(interface, target, a, b, c, d, f)` with the offscreen target.
fn draw_target(e: &mut Engine, words: [u32; 5]) {
    let target = held(e, TARGET_POINTER);
    let interface = interface(e);
    let [a, b, c, d, f] = words;
    e.call(
        DRAW_TARGET_TO_TEXTURE,
        &args![interface, target, a, b, c, d, f],
    );
}

/// `SetCameraFOV(root, fov, 0, camera, 0)` (the culling family's `00c52020`).
fn camera_fov(e: &mut Engine, root: u32, fov: f32, camera: u32) {
    typed_call!(
        culling::FAMILY,
        0x00c5_2020,
        culling::scene_graph::set_camera_fov(
            e,
            Ptr::new(root),
            fov,
            false,
            Ptr::new(camera),
            false
        )
    );
}

/// `SetCameraFOV(root, fov, 0, made, 0)` then the field of view's set, each with a fresh field of
/// view (`00874900` on the player when `own`, else the player's `00710ab0`).
fn set_camera_fov(e: &mut Engine, root: u32, own: bool) {
    let fov = player_fov(e, own);
    camera_fov(e, root, fov, 0);
    let fov = player_fov(e, own);
    typed_call!(
        shader::FAMILY,
        0x00b5_4000,
        shader::tasks::fov_ratio(e, fov)
    );
}

/// The field of view: the player's +0x674 (`00874900`) when `own`, else `00710ab0` on the player.
/// The exe's `00874900` loads the float with `FLD` and its callers push it with `FSTP`, so a
/// signalling NaN arrives quiet, as the translation's call by address gives it.
fn player_fov(e: &mut Engine, own: bool) -> f32 {
    let player = player(e);
    if own {
        let fov = typed_call!(FAMILY, 0x0087_4900, fov(e, Ptr::new(player)));
        f32::from_bits(engine_core::x87::x87_quiet_bits(fov.to_bits()))
    } else {
        typed_call!(
            scene::FAMILY,
            0x0071_0ab0,
            scene::frame::float_at_670(e, Ptr::new(player))
        )
    }
}

/// Whether the interface mode is not 4 (`0044ddc0` on `011f2250`).
fn mode_not_4(e: &mut Engine) -> bool {
    typed_call!(
        leaf::FAMILY,
        0x0044_ddc0,
        leaf::word_at_8(e, INTERFACE_MODE)
    ) != 4
}

// Typed from 008746d0
/// `thiscall(main, _)`: the player's node drawn into the offscreen interface target. The image-space
/// manager and the decal object are read first, then the player's first-person node, the root's
/// scene target and whether the player is aiming (`008bbc10`). Aiming: the borrowed image-space
/// texture (`004ebbc0` group 4, `00874900`'s texture) made current with the decal object's colour
/// pushed (slots +0xb4 and +0xb0); else the shader state's set. The node's flag cleared, the field of
/// view the player's own, the node accumulated into the `Main` object's +0x90 accumulator and drawn
/// (`00b6c0d0`), the field of view and the flag put back, then the decal's colour popped (+0xac) or
/// the group ended. One stack word is not read.
pub fn first_person_node(e: &mut Engine, this: Ptr, _unused: u32) {
    engine_core::draw_thread::finish_at(e, 0x0087_46d0);
    let image_space = e.global::<u32>(IMAGE_SPACE);
    let decal = e.global::<u32>(DECAL);
    let node = player_node(e, 1);
    let root = root(e);
    let target = scene_target(e, root);
    let player = player(e);
    let aiming = e.call(0x008b_bc10, &args![player]).u8() != 0;
    let accumulator_slot = this.addr().wrapping_add(0x90);
    e.with_stack(0x10, |e, color| {
        let color = color.addr();
        e.call(COLOR_CTOR, &args![color, 0.0f32, 0.0f32, 0.0f32, 0.0f32]);
        if aiming {
            let borrowed = e.call(0x004e_bbc0, &args![image_space, 4u32]).u32();
            let texture = typed_call!(FAMILY, 0x0087_48d0, borrow_texture(e, Ptr::new(borrowed)));
            e.call(PREPARE_STATE, &args![]);
            e.vcall(decal, 0xb4, &args![color]);
            e.vcall(decal, 0xb0, &args![0x011f_4998u32]);
            let group = typed_call!(
                scene::FAMILY,
                0x00b6_b260,
                scene::frame::render_target_group(e, Ptr::new(texture))
            );
            e.call(SET_GROUP, &args![1u32, group]);
        } else {
            e.call(SET_SHADER_STATE, &args![0u32, 1u32]);
        }
        let saved_flag = flag(e, node);
        set_flag(e, node, 0);
        set_camera_fov(e, root, true);
        let accumulator = held(e, accumulator_slot);
        typed_call!(
            scene::FAMILY,
            0x004a_0fd0,
            scene::frame::set_accumulator(e, Ptr::new(target), Ptr::new(accumulator))
        );
        let root_child = child(e, root);
        e.call(ACCUMULATE_SCENE, &args![root_child, node, target]);
        let accumulator = held(e, accumulator_slot);
        let root_child = child(e, root);
        e.call(0x00b6_c0d0, &args![root_child, accumulator, 0u32]);
        typed_call!(
            scene::FAMILY,
            0x004a_0fd0,
            scene::frame::set_accumulator(e, Ptr::new(target), Ptr::new(0))
        );
        set_camera_fov(e, root, false);
        set_flag(e, node, saved_flag);
        if aiming {
            e.vcall(decal, 0xac, &args![color]);
            e.call(PREPARE_STATE, &args![]);
        } else {
            e.call(END_GROUP, &args![1u32]);
        }
    });
}

// Typed from 008748d0
/// `thiscall(group)`: `ImageSpaceTexture::BorrowRenderedTexture` (`00ba3840`, Xbox PDB) with `0x27`
/// on the group's +0x7c, then its `GetRenderedTexture` (`00ba3770`).
pub fn borrow_texture(e: &mut Engine, this: Ptr) -> u32 {
    let texture = this.addr().wrapping_add(0x7c);
    e.call(0x00ba_3840, &args![texture, 0x27u32]);
    typed_call!(
        scene::FAMILY,
        0x00ba_3770,
        scene::frame::rendered_texture_of(e, Ptr::new(texture))
    )
}

// Typed from 00874900
/// `thiscall(player)`: the float at +0x674, in `ST0`.
pub fn fov(e: &mut Engine, this: Ptr) -> f32 {
    e.mem.f32(this.addr().wrapping_add(0x674))
}

// Typed from 00874920
/// `thiscall(main, accumulator, target)`: the refraction normals. Under a profiler scope (kind
/// `0x27`, line `0x20d5`) the root's child accumulated into `accumulator` with `target`
/// (`00b64570`). `this` is not read.
pub fn refraction_normals(e: &mut Engine, _this: Ptr, accumulator: u32, target: u32) {
    engine_core::draw_thread::finish_at(e, 0x0087_4920);
    e.with_stack(0x10, |e, guard| {
        let guard = guard.addr();
        scope_open(e, guard, 0x27, SOURCE_FILE_NAME, 0x20d5);
        let root_child = child(e, root(e));
        e.call(0x00b6_4570, &args![accumulator, root_child, target]);
        scope_close(e, guard);
    });
}

// Typed from 008749b0
/// `thiscall(main)`: the offscreen target's two overlay draws. Nothing without the interface's
/// pointer (`005585e0`); the target of `011deb38` made (`00b6e110` with `0x2f`) when it is empty;
/// then, with the interface object's own pointer empty, the target set, the interface's pointer
/// still there and its byte +0x118 set (`00874aa0`), `DrawTargetToTexture` twice and 1. `this` is
/// not read.
pub fn overlay_target(e: &mut Engine, _this: Ptr) -> u8 {
    if !interface_holds(e) {
        return 0;
    }
    if held(e, TARGET_POINTER) == 0 {
        let renderer = e.global::<u32>(RENDERER);
        let manager = e.global::<u32>(TEXTURE_MANAGER);
        let created = e
            .call(
                0x00b6_e110,
                &args![manager, renderer, 0x2fu32, 0u32, 0u32, 0u32],
            )
            .u32();
        typed_call!(
            scene::FAMILY,
            0x0066_b0d0,
            scene::helpers::pointer_assign(e, Ptr::new(TARGET_POINTER), Ptr::new(created))
        );
    }
    let object = interface(e);
    if held(e, object) != 0 || held(e, TARGET_POINTER) == 0 || !interface_holds(e) {
        return 0;
    }
    let object = interface(e);
    if typed_call!(FAMILY, 0x0087_4aa0, byte_118(e, Ptr::new(object))) == 0 {
        return 0;
    }
    draw_target(e, [0, 1, 0, 7, 0]);
    draw_target(e, [1, 1, 0, 1, 1]);
    1
}

// Typed from 00874aa0
/// `thiscall(interface)`: the byte at +0x118.
pub fn byte_118(e: &mut Engine, this: Ptr) -> u8 {
    e.mem.u8(this.addr().wrapping_add(0x118))
}

// Typed from 00874ac0
/// `thiscall(main, _)`: with the interface's pointer (`005585e0`), the render state prepared, the
/// shader state set, the offscreen target drawn to the texture, the group ended and the target drawn
/// a second time. One stack word is not read.
pub fn overlay_draws(e: &mut Engine, _this: Ptr, _unused: u32) {
    if !interface_holds(e) {
        return;
    }
    e.call(PREPARE_STATE, &args![]);
    e.call(SET_SHADER_STATE, &args![0u32, 1u32]);
    draw_target(e, [0, 0, 1, 7, 0]);
    e.call(END_GROUP, &args![1u32]);
    draw_target(e, [0, 0, 0, 1, 1]);
}

// Typed from 00874b50
/// `thiscall(main, texture, _, slot)`: when `004e9510` answers non-zero, `texture`'s group made
/// current in `slot` (`00b6b260`, `00b6b8d0`). The exe's two getters before it (the image-space
/// manager and the decal object) load words nobody uses. `this` and the second word are not read.
pub fn texture_group(e: &mut Engine, _this: Ptr, texture: u32, _unused: u32, slot: u32) {
    if e.call(0x004e_9510, &args![]).u8() == 0 {
        return;
    }
    let group = typed_call!(
        scene::FAMILY,
        0x00b6_b260,
        scene::frame::render_target_group(e, Ptr::new(texture))
    );
    e.call(SET_GROUP, &args![slot, group]);
}

// Typed from 00875e40
/// `thiscall(main, accumulator, last)`: the water pass. Outside interface mode 4 the camera gets the
/// player's field of view (`00710ab0`), which the field of view's set always takes; then a temporary
/// (`004ad0c0` with `0x101`, `004ad1d0` at the end) handed to the root's child's slot +0x48, whose
/// answer (outside mode 4) the camera's field of view also gets, with the player's own (`00874900`);
/// under a profiler scope (kind `0x27`, line `0x234c`) the root's child accumulated through
/// `00b65550` with that answer and `last`, and the answer deleted (slot 0 with 1) when set. `this` is
/// not read.
pub fn water_pass(e: &mut Engine, _this: Ptr, accumulator: u32, last: u32) {
    engine_core::draw_thread::finish_at(e, 0x0087_5e40);
    let root = root(e);
    if mode_not_4(e) {
        let fov = player_fov(e, false);
        camera_fov(e, root, fov, 0);
    }
    let fov = player_fov(e, false);
    typed_call!(
        shader::FAMILY,
        0x00b5_4000,
        shader::tasks::fov_ratio(e, fov)
    );
    e.with_stack(0x20, |e, frame| {
        let temporary = frame.addr();
        let guard = temporary + 0x10;
        e.call(0x004a_d0c0, &args![temporary, 0x101u32]);
        let root_child = child(e, root);
        let made = e.vcall(root_child, 0x48, &args![temporary]).u32();
        if mode_not_4(e) {
            let fov = player_fov(e, true);
            camera_fov(e, root, fov, made);
        }
        scope_open(e, guard, 0x27, SOURCE_FILE_NAME, 0x234c);
        let root_child = child(e, root);
        e.call(0x00b6_5550, &args![accumulator, root_child, made, last]);
        if made != 0 {
            e.vcall(made, 0, &args![1u32]);
        }
        scope_close(e, guard);
        e.call(0x004a_d1d0, &args![temporary]);
    });
}

// Typed from 00875fa0
/// `thiscall(main, accumulator, last)`: `00b651e0(accumulator, root's child, last)`. `this` is not
/// read. Unreachable in the exe: its one caller, the world frame `00870bd0` at `00870fdc`, sits
/// behind a jump that is always taken (`XOR ECX,ECX; JZ`), so neither the translation nor the typed
/// world frame calls it; it is typed for callers by address only.
pub fn water_accumulate(e: &mut Engine, _this: Ptr, accumulator: u32, last: u32) {
    let root_child = child(e, root(e));
    e.call(0x00b6_51e0, &args![accumulator, root_child, last]);
}

// Typed from 00876830
/// `thiscall(main, _, _)`: the interface's render target: the render state prepared (`00b6b790`).
/// The two stack words are not read.
pub fn interface_target(e: &mut Engine, _this: Ptr, _unused: u32, _unused_2: u32) {
    e.call(PREPARE_STATE, &args![]);
}

// Typed from 00876a00
/// `thiscall(group)`: `ImageSpaceTexture::ReturnRenderedTexture` (`00ba39a0`, Xbox PDB) on the
/// group's +0x7c.
pub fn return_texture(e: &mut Engine, this: Ptr) {
    typed_call!(
        scene::FAMILY,
        0x00ba_39a0,
        scene::frame::return_rendered_texture(e, Ptr::new(this.addr().wrapping_add(0x7c)))
    );
}

// Typed from 00876a20
/// `thiscall(main, object)`: the interface's end. With the byte `011a9604` cleared around it,
/// `004e9bb0(object, 00874690())` and `00b65ec0` on the `Main` object's +0x94 accumulator.
pub fn interface_end(e: &mut Engine, this: Ptr, object: u32) {
    let saved: u8 = e.global(0x011a_9604);
    e.set_global(0x011a_9604, 0u8);
    let first = typed_call!(FAMILY, 0x0087_4690, super::pass::held_7840(e));
    e.call(0x004e_9bb0, &args![object, first]);
    let accumulator = held(e, this.addr().wrapping_add(0x94));
    e.call(0x00b6_5ec0, &args![accumulator]);
    e.set_global(0x011a_9604, saved);
}
