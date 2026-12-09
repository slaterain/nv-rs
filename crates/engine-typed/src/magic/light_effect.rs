//! `LightEffect` (the Xbox PDB unit `fallout/magic/lighteffect`, translated in `lighteffect.rs`),
//! native: the effect that gives its target's 3D a point light, with its constructor and
//! destructors, copy, copy data, start, update, finish, the light's attach and detach, the best
//! light walk, the point divide, the create and the load finishers and revert.
//!
//! **Native.** Calls into this family go through `typed_call!`; the `ActiveEffect` base methods,
//! the node and renderer calls, the settings and the player's node stay by address. The JIP LN
//! NVSE seams (`0x80ECA8` and `0x80EA39`) are kept where the translation has them.
//!
//! **Floats.** Every x87 step is computed at the running thread's precision (engine-core's x87
//! helpers), each stored as a float where the exe stores one.

use super::active_effect;
use super::FAMILY;
use engine_core::extend::jip_patches;
use engine_core::ptr::Ptr;
use engine_core::typed::leaf;
use engine_core::x87::{
    x87_add, x87_div, x87_load32, x87_m32, x87_mul, x87_quiet_bits, x87_store32,
};
use engine_core::{args, entry, typed_call, AbiFn, Engine};

/// `LightEffect`'s vtable (`0107a2cc`).
const LIGHT_EFFECT_VTABLE: u32 = 0x0107_a2cc;
/// The `ActiveEffect` constructor `00803d30` (`thiscall`, `RET 0xC`: caster, spell, effect
/// item).
const ACTIVE_EFFECT_CONSTRUCTOR: u32 = 0x0080_3d30;
/// The `ActiveEffect` destructor body `00803ed0` (`thiscall`).
const ACTIVE_EFFECT_DESTRUCTOR: u32 = 0x0080_3ed0;
/// `004534f0` (`thiscall`, `RET 4`): the base `Revert` body.
const BASE_REVERT: u32 = 0x0045_34f0;
/// `NiPointer` helpers on the light slot (`ECX` = the slot): `00633c90` constructs it from
/// a pointer, `0066b0d0` assigns a pointer, `006e5cc0` assigns another `NiPointer`,
/// `0045cec0` destroys it (all `RET 4` but the destructor).
const POINTER_CONSTRUCT: u32 = 0x0063_3c90;
const POINTER_ASSIGN: u32 = 0x0066_b0d0;
const POINTER_ASSIGN_POINTER: u32 = 0x006e_5cc0;
const POINTER_DESTRUCT: u32 = 0x0045_cec0;
/// `00401000` / `00401030`: the game's `operator new` and `operator delete` (`cdecl`).
const ALLOCATE: u32 = 0x0040_1000;
const DEALLOCATE: u32 = 0x0040_1030;
/// `0059bb30` (`thiscall`): the effect's magic target.
const GET_MAGIC_TARGET: u32 = 0x0059_bb30;
/// `MagicTarget::GetTargetAsActor` (`00822b40`, `thiscall`).
const GET_TARGET_AS_ACTOR: u32 = 0x0082_2b40;
/// `__RTDynamicCast` (`cdecl`: object, 0, source type, target type, 0) and the RTTI type
/// descriptors `.?AVActiveEffect@@` and `.?AVLightEffect@@`.
const RT_DYNAMIC_CAST: u32 = 0x00ec_43fb;
const TYPE_ACTIVE_EFFECT: u32 = 0x011a_0d1c;
const TYPE_LIGHT_EFFECT: u32 = 0x011a_116c;
/// `00450b80` (`cdecl`, one word): the shadow scene node (`ShadowSceneNode *`) for the index.
const SHADOW_SCENE_NODE: u32 = 0x0045_0b80;
/// `ShadowSceneNode::GetLight` (`00b5b4a0`, `RET 4`), `AddLight` (`00b5c940`, `RET 8`) and
/// `RemoveLight` (`00b5eed0`, `RET 4`) (engine map names).
const SHADOW_SCENE_NODE_GET_LIGHT: u32 = 0x00b5_b4a0;
const SHADOW_SCENE_NODE_ADD_LIGHT: u32 = 0x00b5_c940;
const SHADOW_SCENE_NODE_REMOVE_LIGHT: u32 = 0x00b5_eed0;
/// `009611e0` (`thiscall`): the word at +0x18 of the light (its parent node).
const PARENT_NODE: u32 = 0x0096_11e0;
/// `TESObjectREFR::KillLight` (`00572a50`, `thiscall`, `RET 4`).
const KILL_LIGHT: u32 = 0x0057_2a50;
/// `TESObjectREFR::GetSpellEffectLight` (`00572750`, `thiscall`) and the setter
/// `00572770` (`thiscall`, `RET 4`).
const GET_SPELL_EFFECT_LIGHT: u32 = 0x0057_2750;
const SET_SPELL_EFFECT_LIGHT: u32 = 0x0057_2770;
/// The number of light effects with a light (`011dc304`).
const LIGHT_COUNT: u32 = 0x011d_c304;
/// The setting whose integer value is the most light effects allowed (`011d1d18`, read
/// through `0043d4d0`, which answers the address of its value).
const MAX_LIGHTS_SETTING: u32 = 0x011d_1d18;
const SETTING_INT_VALUE: u32 = 0x0043_d4d0;
/// `00403e20` (`thiscall`): the address of a `float` setting's value.
const SETTING_VALUE: u32 = 0x0040_3e20;
/// The `float` settings `AttachLight` reads (their names are not in the exe's data).
const RADIUS_ADD_SETTING: u32 = 0x011d_1980;
const RADIUS_SCALE_SETTING: u32 = 0x011d_15e0;
const OFFSET_X_SETTING: u32 = 0x011d_1a30;
const OFFSET_Y_SETTING: u32 = 0x011d_1a84;
const OFFSET_Z_SETTING: u32 = 0x011d_15ec;
/// `007df1d0` (`thiscall`): the active effect's effect setting.
const EFFECT_SETTING: u32 = 0x007d_f1d0;
/// `004fd380` (`thiscall`, `ECX` = the effect setting): its light form.
const SETTING_LIGHT: u32 = 0x004f_d380;
/// `005b5e40` (`cdecl`, one word): prints an editor warning.
const EDITOR_WARNING: u32 = 0x005b_5e40;
/// `"EDITOR: Light Effect has no Light object associated with it. ..."` (`0107a328`).
const TEXT_NO_LIGHT: u32 = 0x0107_a328;
/// `00aa13e0` (`cdecl`, one word) and the `NiPointLight` constructor `00a7d670`
/// (`thiscall`).
const ALLOCATE_OBJECT: u32 = 0x00aa_13e0;
const POINT_LIGHT_CONSTRUCTOR: u32 = 0x00a7_d670;
/// `005e3fc0` (`thiscall`): the light form's colour (bytes red, green, blue).
const LIGHT_COLOR: u32 = 0x005e_3fc0;
/// `255.0` (`float`, `01023cd8`).
const COLOR_SCALE: u32 = 0x0102_3cd8;
/// Light setters (`thiscall`, `ECX` = the light): diffuse colour `004bc2e0` (`RET 4`, a
/// point's address), the radius point `0050dd50` (`RET 4`), a `float` `0050dd20` (`RET 4`),
/// the translation `004bc1f0` (`RET 0xC`, three `float`s).
const LIGHT_SET_DIFFUSE: u32 = 0x004b_c2e0;
const LIGHT_SET_RADIUS: u32 = 0x0050_dd50;
const LIGHT_SET_FLOAT: u32 = 0x0050_dd20;
const LIGHT_SET_TRANSLATE: u32 = 0x004b_c1f0;
/// `006d2c40` (`thiscall`, `ECX` = the light form): a `float` in `ST0`.
const LIGHT_FORM_FLOAT: u32 = 0x006d_2c40;
/// The active effect's magnitude (`00495460`: the `float` at +0x1C, in `ST0`).
const MAGNITUDE: u32 = 0x0049_5460;
/// `TESObjectREFR::GetScale` (`00567400`, `ST0`) and `Actor::GetHeight`
/// (`008853a0`, `ST0`).
const GET_SCALE: u32 = 0x0056_7400;
const GET_HEIGHT: u32 = 0x0088_53a0;
/// The player (`011dea3c`) and the player's node getter `00950bb0` (`thiscall`, `RET 4`).
const PLAYER: u32 = 0x011d_ea3c;
const PLAYER_NODE: u32 = 0x0095_0bb0;
/// `00810fd0` (`thiscall`): the word at +0x98 of the effect setting (its archetype).
const SETTING_ARCHETYPE: u32 = 0x0081_0fd0;
/// `00705cf0` (`thiscall`): a `bool` of the active effect (the walk skips it when true).
const EFFECT_SKIPPED: u32 = 0x0070_5cf0;

fn cast_to(e: &mut Engine, object: u32, from: u32, to: u32) -> u32 {
    e.call(RT_DYNAMIC_CAST, &args![object, 0u32, from, to, 0u32])
        .u32()
}

fn target_actor(e: &mut Engine, this: Ptr) -> u32 {
    if e.call(GET_MAGIC_TARGET, &args![this]).u32() == 0 {
        return 0;
    }
    let target = e.call(GET_MAGIC_TARGET, &args![this]).u32();
    e.call(GET_TARGET_AS_ACTOR, &args![target]).u32()
}

fn light(e: &mut Engine, this: Ptr) -> u32 {
    typed_call!(
        leaf::FAMILY,
        0x0055_9450,
        leaf::word_at_0(e, this.addr().wrapping_add(0x48))
    )
}

/// The address of a `float` setting's value.
fn setting_value(e: &mut Engine, setting: u32) -> u32 {
    e.call(SETTING_VALUE, &args![setting]).u32()
}

/// `AttachLight`'s attach through the node's slot +0xDC (`0x80ECA8`). JIP LN NVSE's G66 (a
/// fix, the row `NV_JIP_GAME_PATCHES`; 26 bytes at `0x80ECA8`) tests the node first.
#[inline]
fn jip_skips_attach(e: &mut Engine, node: u32) -> bool {
    e.jip_patches() & jip_patches::FIXES != 0 && e.site(0x0080_eca8, &[node]).is_some()
}

/// The size `AttachLight` allocates the effect's point light at (the `PUSH 0xFC` at
/// `0x80EA38`): 0xFC, or JIP's H03 seam answer when JIP is installed.
fn point_light_size(e: &mut Engine) -> u32 {
    if e.jip_patches() & jip_patches::INSTALLED != 0 {
        e.site(0x0080_ea39, &[]).unwrap_or(0xfc)
    } else {
        0xfc
    }
}

// Typed from 0080e610
/// The `LightEffect` constructor (`thiscall`, `RET 0xC`): the `ActiveEffect` constructor
/// (`00803d30`) with the caster, spell and effect item, its vtable (`0107a2cc`), then the
/// light pointer at +0x48 constructed null (`00633c90`) and assigned null (`0066b0d0`).
/// Returns `this`.
pub fn fn_0080e610(e: &mut Engine, this: Ptr, caster: u32, spell: u32, effect: u32) -> Ptr {
    e.call(
        ACTIVE_EFFECT_CONSTRUCTOR,
        &args![this, caster, spell, effect],
    );
    e.mem.set_u32(this.addr(), LIGHT_EFFECT_VTABLE);
    let slot = this.addr().wrapping_add(0x48);
    e.call(POINTER_CONSTRUCT, &args![slot, 0u32]);
    e.call(POINTER_ASSIGN, &args![slot, 0u32]);
    this
}

// Typed from 0080e6a0
/// `LightEffect`'s scalar deleting destructor (`thiscall`, `RET 4`): the destructor
/// (`fn_0080e6d0`), then `operator delete` (`00401030`) when bit 0 of the flags is set.
/// Returns `this`.
pub fn light_effect_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(FAMILY, 0x0080_e6d0, fn_0080e6d0(e, this));
    if flags & 1 != 0 {
        e.call(DEALLOCATE, &args![this]);
    }
    this
}

// Typed from 0080e6d0
/// The `LightEffect` destructor (`thiscall`): destroys the light pointer at +0x48
/// (`0045cec0`), then runs the `ActiveEffect` destructor body (`00803ed0`). It does not put
/// a vtable back.
pub fn fn_0080e6d0(e: &mut Engine, this: Ptr) {
    e.call(POINTER_DESTRUCT, &args![this.addr().wrapping_add(0x48)]);
    e.call(ACTIVE_EFFECT_DESTRUCTOR, &args![this]);
}

// Typed from 0080e730
/// `LightEffect::Copy` (Xbox PDB): a new `LightEffect` (0x4C bytes, `00401000`) with this
/// effect's caster (+0x28), spell (+8) and effect item (+0xC), or null when the allocation
/// failed; this effect's slot +0x44 (`CopyData`) copies itself into it. Returns it.
pub fn light_effect_copy(e: &mut Engine, this: Ptr) -> u32 {
    let base = this.addr();
    let block = e.call(ALLOCATE, &args![0x4cu32]).u32();
    let copy = if block != 0 {
        let caster = e.mem.u32(base + 0x28);
        let spell = e.mem.u32(base + 8);
        let effect = e.mem.u32(base + 0xc);
        typed_call!(
            FAMILY,
            0x0080_e610,
            fn_0080e610(e, Ptr::new(block), caster, spell, effect)
        )
        .addr()
    } else {
        0
    };
    e.vcall(base, 0x44, &args![copy]);
    copy
}

// Typed from 0080e7e0
/// `LightEffect::CopyData` (Xbox PDB; `thiscall`, `RET 4`): `ActiveEffect::CopyData` into
/// the target, then, when the target is a `LightEffect` (`__RTDynamicCast`), its light
/// pointer (+0x48) is assigned this effect's (`006e5cc0`).
pub fn light_effect_copy_data(e: &mut Engine, this: Ptr, target: u32) {
    typed_call!(
        FAMILY,
        0x0080_4090,
        active_effect::active_effect_copy_data(e, Ptr::new(this.addr()), Ptr::new(target))
    );
    let light_effect = cast_to(e, target, TYPE_ACTIVE_EFFECT, TYPE_LIGHT_EFFECT);
    if light_effect != 0 {
        e.call(
            POINTER_ASSIGN_POINTER,
            &args![
                light_effect.wrapping_add(0x48),
                this.addr().wrapping_add(0x48)
            ],
        );
    }
}

// Typed from 0080e830
/// `LightEffect::Start` (Xbox PDB): for a target actor, runs
/// [`light_effect_attach_best_light_effect`] on the actor's magic target (`actor + 0x94`).
pub fn light_effect_start(e: &mut Engine, this: Ptr) {
    let actor = target_actor(e, this);
    if actor != 0 {
        // The exe tests the actor again for the base-class adjustment.
        let target = if actor != 0 {
            actor.wrapping_add(0x94)
        } else {
            0
        };
        typed_call!(
            FAMILY,
            0x0080_ee50,
            light_effect_attach_best_light_effect(e, target)
        );
    }
}

// Typed from 0080e8a0
/// `LightEffect::Update` (Xbox PDB; `thiscall`, `RET 4`, the elapsed time unread): with a
/// light and a shadow scene node (`00450b80(0)`), adds the light to the node
/// (`ShadowSceneNode::AddLight(light, 1)`) when `GetLight` does not find it there.
pub fn light_effect_update(e: &mut Engine, this: Ptr, _unused_1: f32) {
    if light(e, this) == 0 {
        return;
    }
    let node = e.call(SHADOW_SCENE_NODE, &args![0u32]).u32();
    if node == 0 {
        return;
    }
    let current = light(e, this);
    if e.call(SHADOW_SCENE_NODE_GET_LIGHT, &args![node, current])
        .u32()
        == 0
    {
        let current = light(e, this);
        e.call(SHADOW_SCENE_NODE_ADD_LIGHT, &args![node, current, 1u32]);
    }
}

// Typed from 0080e900
/// `LightEffect::Finish` (Xbox PDB): detaches the light ([`light_effect_detach_light`]),
/// then lets the best remaining light effect of the target actor take the light
/// ([`light_effect_attach_best_light_effect`] on `actor + 0x94`).
pub fn light_effect_finish(e: &mut Engine, this: Ptr) {
    typed_call!(FAMILY, 0x0080_ed60, light_effect_detach_light(e, this));
    let actor = target_actor(e, this);
    if actor != 0 {
        let target = if actor != 0 {
            actor.wrapping_add(0x94)
        } else {
            0
        };
        typed_call!(
            FAMILY,
            0x0080_ee50,
            light_effect_attach_best_light_effect(e, target)
        );
    }
}

// Typed from 0080e970
/// `LightEffect::AttachLight` (Xbox PDB). Only when the effect has no light yet, its target
/// actor has no spell-effect light (`00572750`) and the light count (`011dc304`) is not
/// above the setting at `011d1d18`: makes the setting's light form's `NiPointLight` and
/// places it (colour, radius, float, translation), adds it to the shadow scene node,
/// attaches it under the actor's node through the node's slot +0xDC (with the JIP seams at
/// `0x80ECA8` and `0x80EA39`), records it on the actor (`00572770`) and counts it.
pub fn light_effect_attach_light(e: &mut Engine, this: Ptr) {
    let actor = target_actor(e, this);
    if light(e, this) != 0 || actor == 0 {
        return;
    }
    if e.call(GET_SPELL_EFFECT_LIGHT, &args![actor]).u32() != 0 {
        return;
    }
    let max_lights = e.call(SETTING_INT_VALUE, &args![MAX_LIGHTS_SETTING]).u32();
    if e.mem.i32(LIGHT_COUNT) > e.mem.i32(max_lights) {
        return;
    }
    let setting = e.call(EFFECT_SETTING, &args![this]).u32();
    let light_form = e.call(SETTING_LIGHT, &args![setting]).u32();
    if light_form == 0 {
        e.call(EDITOR_WARNING, &args![TEXT_NO_LIGHT]);
        return;
    }
    let size = point_light_size(e);
    let block = e.call(ALLOCATE_OBJECT, &args![size]).u32();
    let new_light = if block != 0 {
        e.call(POINT_LIGHT_CONSTRUCTOR, &args![block]).u32()
    } else {
        0
    };
    let slot = this.addr().wrapping_add(0x48);
    e.call(POINTER_ASSIGN, &args![slot, new_light]);
    let color = e.call(LIGHT_COLOR, &args![light_form]).u32();
    let red = x87_store32(f64::from(color & 0xff));
    let green = x87_store32(f64::from((color & 0xffff) >> 8 & 0xff));
    let blue = x87_store32(f64::from(color >> 16 & 0xff));
    e.with_stack(0x0c, |e, diffuse| {
        typed_call!(
            leaf::FAMILY,
            0x0041_6870,
            leaf::point3_new(e, diffuse, red, green, blue)
        );
        let scale = x87_quiet_bits(e.mem.u32(COLOR_SCALE));
        typed_call!(
            FAMILY,
            0x0080_ed20,
            fn_0080ed20(e, diffuse, f32::from_bits(scale))
        );
        let current = light(e, this);
        e.call(LIGHT_SET_DIFFUSE, &args![current, diffuse]);
    });
    let add = setting_value(e, RADIUS_ADD_SETTING);
    let magnitude = e.call(MAGNITUDE, &args![this]).f64();
    let sum = x87_add(magnitude, x87_m32(e.mem.u32(add)));
    let scale_value = setting_value(e, RADIUS_SCALE_SETTING);
    let radius = x87_store32(x87_mul(x87_load32(e.mem.u32(scale_value)), sum));
    e.with_stack(0x0c, |e, point| {
        typed_call!(
            leaf::FAMILY,
            0x0041_6870,
            leaf::point3_new(e, point, radius, 0.0f32, 0.0f32)
        );
        let current = light(e, this);
        e.call(LIGHT_SET_RADIUS, &args![current, point]);
    });
    let value = x87_store32(e.call(LIGHT_FORM_FLOAT, &args![light_form]).f64());
    let current = light(e, this);
    e.call(LIGHT_SET_FLOAT, &args![current, value]);
    let node = e.call(SHADOW_SCENE_NODE, &args![0u32]).u32();
    if node != 0 {
        let current = light(e, this);
        e.call(SHADOW_SCENE_NODE_ADD_LIGHT, &args![node, current, 1u32]);
    }
    let x_value = setting_value(e, OFFSET_X_SETTING);
    let scale = e.call(GET_SCALE, &args![actor]).f64();
    let x = x87_store32(x87_mul(scale, x87_m32(e.mem.u32(x_value))));
    let y = e.with_stack(0x0c, |e, out| {
        let point = e.vcall(actor, 0x1dc, &args![out]).u32();
        let y_value = setting_value(e, OFFSET_Y_SETTING);
        let sum = x87_add(
            x87_load32(e.mem.u32(point.wrapping_add(4))),
            x87_m32(e.mem.u32(y_value)),
        );
        let scale = e.call(GET_SCALE, &args![actor]).f64();
        x87_store32(x87_mul(scale, sum))
    });
    let height = e.call(GET_HEIGHT, &args![actor]).f64();
    let z_value = setting_value(e, OFFSET_Z_SETTING);
    let scale = e.call(GET_SCALE, &args![actor]).f64();
    let z = x87_store32(x87_add(x87_mul(scale, x87_m32(e.mem.u32(z_value))), height));
    let current = light(e, this);
    e.call(LIGHT_SET_TRANSLATE, &args![current, x, y, z]);
    let parent = if actor == e.mem.u32(PLAYER) {
        let player = e.mem.u32(PLAYER);
        e.call(PLAYER_NODE, &args![player, 0u32]).u32()
    } else {
        e.vcall(actor, 0x1d0, &[]).u32()
    };
    e.with_stack(4, |e, holder| {
        e.call(POINTER_CONSTRUCT, &args![holder, parent]);
        let node = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, holder));
        if !jip_skips_attach(e, node) {
            let current = light(e, this);
            e.vcall(node, 0xdc, &args![current, 1u32]);
        }
        let current = light(e, this);
        e.call(SET_SPELL_EFFECT_LIGHT, &args![actor, current]);
        let count = e.mem.u32(LIGHT_COUNT).wrapping_add(1);
        e.mem.set_u32(LIGHT_COUNT, count);
        e.call(POINTER_DESTRUCT, &args![holder]);
    });
}

// Typed from 0080ed20
/// Unnamed in the engine map (`thiscall`, `RET 4`): divides the three `float`s at `this` by
/// the argument in place (x87 `FDIV` each, stored as `float`). Returns `this`.
pub fn fn_0080ed20(e: &mut Engine, this: Ptr, divisor: f32) -> Ptr {
    for offset in [0u32, 4, 8] {
        let address = this.addr().wrapping_add(offset);
        let value = x87_div(x87_load32(e.mem.u32(address)), x87_m32(divisor.to_bits()));
        e.mem.set_u32(address, x87_store32(value));
    }
    this
}

// Typed from 0080ed60
/// `LightEffect::DetachLight` (Xbox PDB). With a light: removes it from the shadow scene
/// node (`00450b80(0)`, `RemoveLight`), from its parent node (the parent's slot +0xE8),
/// clears the target actor's light (`TESObjectREFR::KillLight(1)`), assigns the light
/// pointer null and counts the light down (`011dc304`, not below 0).
pub fn light_effect_detach_light(e: &mut Engine, this: Ptr) {
    let actor = target_actor(e, this);
    if light(e, this) == 0 {
        return;
    }
    let node = e.call(SHADOW_SCENE_NODE, &args![0u32]).u32();
    if node != 0 {
        let current = light(e, this);
        e.call(SHADOW_SCENE_NODE_REMOVE_LIGHT, &args![node, current]);
    }
    let current = light(e, this);
    let parent = e.call(PARENT_NODE, &args![current]).u32();
    if parent != 0 {
        let current = light(e, this);
        e.vcall(parent, 0xe8, &args![current]);
    }
    if actor != 0 {
        e.call(KILL_LIGHT, &args![actor, 1u32]);
    }
    e.call(POINTER_ASSIGN, &args![this.addr().wrapping_add(0x48), 0u32]);
    let count = e.mem.i32(LIGHT_COUNT).wrapping_sub(1);
    e.mem.set_u32(LIGHT_COUNT, count as u32);
    if count < 0 {
        e.mem.set_u32(LIGHT_COUNT, 0);
    }
}

// Typed from 0080ee50
/// `LightEffect::AttachBestLightEffect` (Xbox PDB; `cdecl`, one word: the magic target).
/// Walks the target's active effects (its slot +8 answers the list) and, of the light
/// effects among them (effect setting archetype 0xD, `00810fd0`; `00705cf0` false; cast to
/// `LightEffect`), keeps the one with the greatest magnitude (`00495460`, compared as the
/// exe compares: a later one wins only when strictly greater), detaching the light of each
/// other one ([`light_effect_detach_light`]); the winner gets
/// [`light_effect_attach_light`].
pub fn light_effect_attach_best_light_effect(e: &mut Engine, target: u32) {
    if target == 0 {
        return;
    }
    let mut best = 0u32;
    let mut node = e.vcall(target, 8, &[]).u32();
    while node != 0 && !typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, node)) {
        let item = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
        let effect = e.mem.u32(item);
        if effect != 0 {
            let setting = e.call(EFFECT_SETTING, &args![effect]).u32();
            if e.call(SETTING_ARCHETYPE, &args![setting]).u32() == 0xd
                && !e.call(EFFECT_SKIPPED, &args![effect]).bool()
            {
                let candidate = cast_to(e, effect, TYPE_ACTIVE_EFFECT, TYPE_LIGHT_EFFECT);
                let replaces = if best == 0 {
                    true
                } else {
                    let best_magnitude = e.call(MAGNITUDE, &args![best]).f64();
                    let candidate_magnitude = e.call(MAGNITUDE, &args![candidate]).f64();
                    // FCOMP / TEST AH,0x41 / JNZ: replaced only when greater.
                    candidate_magnitude > best_magnitude
                };
                if replaces {
                    if best != 0 {
                        typed_call!(
                            FAMILY,
                            0x0080_ed60,
                            light_effect_detach_light(e, Ptr::new(best))
                        );
                    }
                    best = candidate;
                } else {
                    typed_call!(
                        FAMILY,
                        0x0080_ed60,
                        light_effect_detach_light(e, Ptr::new(candidate))
                    );
                }
            }
        }
        node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
    }
    if best != 0 {
        typed_call!(
            FAMILY,
            0x0080_e970,
            light_effect_attach_light(e, Ptr::new(best))
        );
    }
}

// Typed from 0080ef50
/// Unnamed in the engine map (`cdecl`, three words): a new `LightEffect` (0x4C bytes,
/// `00401000`) with the caster, spell and effect item, or null when the allocation failed.
pub fn fn_0080ef50(e: &mut Engine, caster: u32, spell: u32, effect: u32) -> u32 {
    let block = e.call(ALLOCATE, &args![0x4cu32]).u32();
    if block != 0 {
        typed_call!(
            FAMILY,
            0x0080_e610,
            fn_0080e610(e, Ptr::new(block), caster, spell, effect)
        )
        .addr()
    } else {
        0
    }
}

// Typed from 0080efd0
/// `LightEffect::FinishInitLoadGame` (Xbox PDB; `thiscall`, `RET 4`):
/// `ActiveEffect::FinishInitLoadGame` with the argument, then this effect's slot +0x50.
pub fn light_effect_finish_init_load_game(e: &mut Engine, this: Ptr, buffer: u32) {
    typed_call!(
        FAMILY,
        0x0080_5760,
        active_effect::active_effect_finish_init_load_game(e, Ptr::new(this.addr()), buffer)
    );
    e.vcall(this.addr(), 0x50, &[]);
}

// Typed from 0080f000
/// `LightEffect::FinishLoadGame` (Xbox PDB; `thiscall`, `RET 4`): `ActiveEffect::
/// FinishLoadGame` with the argument, then this effect's slot +0x50.
pub fn light_effect_finish_load_game(e: &mut Engine, this: Ptr, buffer: u32) {
    typed_call!(
        FAMILY,
        0x0080_67b0,
        active_effect::active_effect_finish_load_game(e, Ptr::new(this.addr()), buffer)
    );
    e.vcall(this.addr(), 0x50, &[]);
}

// Typed from 0080f030
/// `LightEffect::Revert` (Xbox PDB; `thiscall`, `RET 4`): the base body `004534f0` with the
/// argument, then [`light_effect_detach_light`].
pub fn light_effect_revert(e: &mut Engine, this: Ptr, actor: u32) {
    e.call(BASE_REVERT, &args![this, actor]);
    typed_call!(FAMILY, 0x0080_ed60, light_effect_detach_light(e, this));
}

/// This unit's native functions, by exe address.
pub(super) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0080_e610, fn_0080e610(Ptr, u32, u32, u32) -> Ptr),
        entry!(0x0080_e6a0, light_effect_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x0080_e6d0, fn_0080e6d0(Ptr)),
        entry!(0x0080_e730, light_effect_copy(Ptr) -> u32),
        entry!(0x0080_e7e0, light_effect_copy_data(Ptr, u32)),
        entry!(0x0080_e830, light_effect_start(Ptr)),
        entry!(0x0080_e8a0, light_effect_update(Ptr, f32)),
        entry!(0x0080_e900, light_effect_finish(Ptr)),
        entry!(0x0080_e970, light_effect_attach_light(Ptr)),
        entry!(0x0080_ed20, fn_0080ed20(Ptr, f32) -> Ptr),
        entry!(0x0080_ed60, light_effect_detach_light(Ptr)),
        entry!(0x0080_ee50, light_effect_attach_best_light_effect(u32)),
        entry!(0x0080_ef50, fn_0080ef50(u32, u32, u32) -> u32),
        entry!(0x0080_efd0, light_effect_finish_init_load_game(Ptr, u32)),
        entry!(0x0080_f000, light_effect_finish_load_game(Ptr, u32)),
        entry!(0x0080_f030, light_effect_revert(Ptr, u32)),
    ]
}
