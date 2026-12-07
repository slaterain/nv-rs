//! `JG/functions/fn_utility.cpp` and `JG/functions/fn_gamebryo.cpp` (JohnnyGuitar NVSE 5.28), the
//! commands that read or change what is drawn: the sky's current colours (`GetCurrentSkyColor`),
//! a block's transform in a reference's 3D (`SetBlockTransform`) and a screen splatter with the
//! script's own textures (`TriggerScreenSplatterEx`).

use crate::commands::{console_echo, Handlers};
use engine_core::prelude::*;
use nvse::commands::{arg_in_buffer, Read};
use nvse::{handled, CommandArgs};
use std::sync::atomic::Ordering;

#[rustfmt::skip]
pub static COMMANDS: Handlers = &[
    (TRIGGER_SCREEN_SPLATTER_EX, trigger_screen_splatter_ex, None),
    (SET_BLOCK_TRANSFORM, set_block_transform, None),
    (GET_CURRENT_SKY_COLOR, get_current_sky_color, None),
];

// The opcodes (each pinned to its slot's name by a test).
pub(crate) const TRIGGER_SCREEN_SPLATTER_EX: u32 = 0x31ef;
pub(crate) const SET_BLOCK_TRANSFORM: u32 = 0x31f2;
pub(crate) const GET_CURRENT_SKY_COLOR: u32 = 0x3272;

// ---- the sky ----

/// `Sky::GetSingleton` (`*011DEA20`) and its `kColors` (+0x3C, `SC_COUNT` (10) `NiColor`s of three
/// floats).
const SKY: u32 = 0x011d_ea20;
const SKY_COLORS: u32 = 0x3c;
const SKY_COLOR_COUNT: u32 = 10;
/// `ScriptVar::data` (+8, a double).
const VAR_DATA: u32 = 8;

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_utility.cpp:
// Cmd_GetCurrentSkyColor_Execute.
/// The sky's colour of the kind (0 to 9, `Sky::SkyColors`) into the three variables (red, green,
/// blue); the result 1, echoed `GetCurrentSkyColor %d >> %f %f %f`. Another kind or a failed read:
/// the result 0, nothing written. Without a sky (5.28 reads through it) the same.
fn get_current_sky_color(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    a.set_result(e, 0.0);
    let read = Read::of(e, &a);
    let kind = read.int(0, 0);
    if !read.ok || kind >= SKY_COLOR_COUNT {
        return handled(true);
    }
    let sky = e.mem.u32(SKY);
    if sky == 0 {
        return handled(true);
    }
    let color = sky + SKY_COLORS + 12 * kind;
    let rgb: [f32; 3] = std::array::from_fn(|i| e.mem.f32(color + 4 * i as u32));
    for (i, v) in rgb.iter().enumerate() {
        let var = read.local(1 + i);
        e.mem.set_f64(var + VAR_DATA, f64::from(*v));
    }
    console_echo(
        e,
        "GetCurrentSkyColor %d >> %f %f %f",
        &args![
            kind,
            f64::from(rgb[0]),
            f64::from(rgb[1]),
            f64::from(rgb[2])
        ],
    );
    a.set_result(e, 1.0);
    handled(true)
}

// ---- block transforms ----

/// `PlayerCharacter::GetSingleton` (`*011DEA3C`); a reference's `renderState` (+0x64) and its
/// `rootNode` (+0x14), and `TESObjectREFR::Get3D` (vtable +0x1D0, slot 0x74).
const PLAYER: u32 = 0x011d_ea3c;
const REFR_RENDER_STATE: u32 = 0x64;
const RENDER_STATE_ROOT: u32 = 0x14;
const GET_3D_SLOT: u32 = 0x1d0;
/// `NiGlobalStringTable::AddString` (`00A5B690`, `cdecl`: the text; the handle, its reference
/// count 8 bytes before it) and `BSUtilities::GetObjectByName` (`00C4B470`, `cdecl`: the scene,
/// the `NiFixedString`'s address, whether to search the scene graph).
pub(super) const ADD_STRING: u32 = 0x00a5_b690;
pub(super) const STRING_COUNT: u32 = 8;
const GET_OBJECT_BY_NAME: u32 = 0x00c4_b470;
/// The block name's buffer (`char cBlockName[128]`).
const BLOCK_NAME_SIZE: usize = 128;
/// `NiAVObject::m_kLocal` (+0x34) and `m_kWorld` (+0x68), each an `NiTransform`: `m_kRotate`
/// (+0), `m_kTranslate` (+0x24), `m_fScale` (+0x30).
const LOCAL_TRANSFORM: u32 = 0x34;
const WORLD_TRANSFORM: u32 = 0x68;
const TRANSLATE: u32 = 0x24;
const SCALE: u32 = 0x30;
/// `NiMatrix3::FromEulerAnglesXYZ` (`00A59540`, `thiscall`: the three angles).
const FROM_EULER: u32 = 0x00a5_9540;

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_gamebryo.cpp: GetRoot, with
// nvse/nvse/GameObjects.cpp: PlayerCharacter::Get3D.
/// The reference's root as `GetRoot(ref, false)` finds it: the player's render state's root (none
/// without a render state), any other reference's `Get3D`.
fn root_3d(e: &mut Engine, reference: u32) -> u32 {
    if reference == e.mem.u32(PLAYER) {
        let state = e.mem.u32(reference + REFR_RENDER_STATE);
        return if state != 0 {
            e.mem.u32(state + RENDER_STATE_ROOT)
        } else {
            0
        };
    }
    e.vcall(reference, GET_3D_SLOT, &args![]).u32()
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/internal/Game/Gamebryo/NiFixedString.cpp:
// NiFixedString::NiFixedString(const char*) and ~NiFixedString, with
// JG/internal/Game/Gamebryo/NiGlobalStringTable.cpp: DecRefCount.
/// A temporary `NiFixedString` of `text` (`AddString`) whose address `f` is handed; then its count
/// taken down (`InterlockedDecrement` at the handle's -8; nothing for a null handle). What `f`
/// answers.
pub(super) fn with_fixed_string(
    e: &mut Engine,
    text: &[u8],
    f: impl FnOnce(&mut Engine, u32) -> u32,
) -> u32 {
    let size = 4 + (text.len() as u32 + 1).next_multiple_of(4);
    e.with_stack(size, |e, block| {
        let slot = block.addr();
        let at = slot + 4;
        e.mem.write(at, text);
        e.mem.set_u8(at + text.len() as u32, 0);
        let handle = e.call(ADD_STRING, &args![at]).u32();
        e.mem.set_u32(slot, handle);
        let found = f(e, slot);
        let handle = e.mem.u32(slot);
        if handle != 0 {
            if let Some(count) = e.mem.atomic_u32(handle.wrapping_sub(STRING_COUNT)) {
                count.fetch_sub(1, Ordering::SeqCst);
            }
        }
        found
    })
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/internal/Game/Bethesda/BSUtilities.cpp:
// BSUtilities::GetObjectByName.
/// The object named `text` in `scene` (the scene graph searched too), asked of `GetObjectByName`
/// with a temporary `NiFixedString` ([`with_fixed_string`]).
fn object_by_name(e: &mut Engine, scene: u32, text: &[u8]) -> u32 {
    with_fixed_string(e, text, |e, name| {
        e.call(GET_OBJECT_BY_NAME, &args![scene, name, 1u32]).u32()
    })
}

/// The object's world transform (`world`) or its local one: its rotation from the three angles
/// (`FromEulerAnglesXYZ`) when `rotate`, else its translation the three values; its scale `scale`
/// when that is 0 or more.
fn set_transform(e: &mut Engine, object: u32, v: [f32; 3], scale: f32, rotate: bool, world: bool) {
    let transform = object
        + if world {
            WORLD_TRANSFORM
        } else {
            LOCAL_TRANSFORM
        };
    if rotate {
        e.call(FROM_EULER, &args![transform, v[0], v[1], v[2]]);
    } else {
        for (i, value) in v.iter().enumerate() {
            e.mem.set_f32(transform + TRANSLATE + 4 * i as u32, *value);
        }
    }
    if scale >= 0.0 {
        e.mem.set_f32(transform + SCALE, scale);
    }
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_gamebryo.cpp:
// Cmd_SetBlockTransform_Execute.
/// The named block of the calling reference's 3D ([`root_3d`]; 5.28's first-person flag is a
/// ninth output `kTransformParams` never fills, so always the third-person root) takes the
/// values: see [`set_transform`] (the "Is Rotation" and "World Data" booleans as the reader stores
/// them; "Update" is read and not used). The result 1. A failed read: the result 0. No calling
/// reference or no block of that name (5.28 reads through both): the result 0, nothing written.
fn set_block_transform(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    a.set_result(e, 0.0);
    let read = Read::of(e, &a);
    let name = arg_in_buffer(e, &read, 0, BLOCK_NAME_SIZE, "SetBlockTransform");
    if !read.ok || a.this_obj == 0 {
        return handled(true);
    }
    let v = [read.float(1, 0.0), read.float(2, 0.0), read.float(3, 0.0)];
    let scale = read.float(4, 0.0);
    let rotate = read.form(5) != 0;
    let world = read.form(6) != 0;
    let root = root_3d(e, a.this_obj);
    let object = object_by_name(e, root, &name);
    if object == 0 {
        return handled(true);
    }
    set_transform(e, object, v, scale, rotate, world);
    a.set_result(e, 1.0);
    handled(true)
}

// ---- the screen splatter ----

/// `TES::GetSingleton` (`*011DEA10`) and `TES::CreateTextureImage` (`004568C0`, `thiscall`: the
/// path, the texture's address, no-file-OK, archive-only).
const TES: u32 = 0x011d_ea10;
const CREATE_TEXTURE_IMAGE: u32 = 0x0045_68c0;
/// The texture paths' buffers (`char[MAX_PATH]`).
const MAX_PATH: usize = 260;
/// `ScreenCustomSplatter`'s globals: the no-fade flag (byte `011C77E9`), enabled (byte
/// `011C77E8`), the splatter count (`011C77DC`) and the root node (`*011C7810`); the HDR flag
/// (byte `011F941E`).
const NO_FADE: u32 = 0x011c_77e9;
const SPLATTER_ENABLED: u32 = 0x011c_77e8;
const SPLATTER_COUNT: u32 = 0x011c_77dc;
const SPLATTER_ROOT: u32 = 0x011c_7810;
const IS_HDR: u32 = 0x011f_941e;
/// `ScreenCustomSplatter::CreateGeometry` (`004DF040`, `cdecl`: the count, the size and opacity
/// multipliers; the new node).
const CREATE_GEOMETRY: u32 = 0x004d_f040;
/// `NiNew` (`00AA13E0`, `cdecl`: the size) of a `BSCustomSplatterExtraData` (0x1C bytes), its
/// constructor (`004DEA80`, `thiscall`: the `BSSplatterData`'s address) and its `kData.fAlpha`
/// (+0x14: `kData` +0xC, `fAlpha` +8 of it).
const NI_NEW: u32 = 0x00aa_13e0;
const SPLATTER_EXTRA_DATA_SIZE: u32 = 0x1c;
const SPLATTER_EXTRA_DATA: u32 = 0x004d_ea80;
const EXTRA_DATA_ALPHA: u32 = 0x14;
/// `BSSplatterData`: `fAge`, `fDuration`, `fAlpha`, `uiCount`.
const SPLATTER_DATA_SIZE: u32 = 0x10;
/// `NiObjectNET::AddExtraData` (`00A5BCA0`, `thiscall`: the extra data).
const ADD_EXTRA_DATA: u32 = 0x00a5_bca0;
/// `NiNode::m_kChildren`'s `m_pBase` (+0xA0); `NiGeometry::shaderProp` (+0xA8);
/// `BSShaderBloodSplatterProperty::spTexture` (+0x60, two `NiPointer`s).
const NODE_CHILDREN: u32 = 0xa0;
const SHADER_PROPERTY: u32 = 0xa8;
const SPLATTER_TEXTURES: u32 = 0x60;
/// `NiRefObject::m_uiRefCount` (+4) and `DeleteThis` (vtable +4).
const REF_COUNT: u32 = 4;
const DELETE_THIS_SLOT: u32 = 4;
/// `NiNode::AttachChild` (vtable +0xDC: the child, first available).
const ATTACH_CHILD_SLOT: u32 = 0xdc;
/// `BSShaderBloodSplatterProperty::SetFadeSourceRecurse` (`00B81420`, `cdecl`: the object, the
/// fade alpha's address).
const SET_FADE_SOURCE_RECURSE: u32 = 0x00b8_1420;
/// `NiAVObject::Update` (`00A59C60`, `thiscall`: the `NiUpdateData`'s address); an
/// `NiUpdateData` (0xC bytes): `fTime` (+0), then five bools (+4 to +8).
const NI_UPDATE: u32 = 0x00a5_9c60;
const UPDATE_DATA_SIZE: u32 = 0xc;

/// `InterlockedIncrement` / `InterlockedDecrement` of an `NiRefObject`'s count by `by`: the new
/// count.
fn add_ref(e: &mut Engine, object: u32, by: u32) -> u32 {
    let at = object + REF_COUNT;
    match e.mem.atomic_u32(at) {
        Some(count) => count.fetch_add(by, Ordering::SeqCst).wrapping_add(by),
        None => {
            let count = e.mem.u32(at).wrapping_add(by);
            e.mem.set_u32(at, count);
            count
        }
    }
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/internal/decoding.h:
// BSShaderBloodSplatterProperty::SetTexture, with JG/internal/Game/Gamebryo/NiRefObject.hpp:
// IncRefCount, DecRefCount.
/// The property's texture `index` is `texture`: when it differs, the old one's count taken down
/// (`DeleteThis` at 0), the new one's taken up.
fn set_texture(e: &mut Engine, property: u32, index: u32, texture: u32) {
    let slot = property + SPLATTER_TEXTURES + 4 * index;
    let old = e.mem.u32(slot);
    if old == texture {
        return;
    }
    if old != 0 && add_ref(e, old, u32::MAX) == 0 {
        e.vcall(old, DELETE_THIS_SLOT, &args![]);
    }
    e.mem.set_u32(slot, texture);
    if texture != 0 {
        add_ref(e, texture, 1);
    }
}

/// `NiNode::GetAt`: the node's child `index`.
fn child(e: &Engine, node: u32, index: u32) -> u32 {
    e.mem.u32(e.mem.u32(node + NODE_CHILDREN) + 4 * index)
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/internal/decoding.h:
// ScreenCustomSplatter::ActivateAlt, with BSCustomSplatterExtraData::Create.
/// With splatters enabled and a count above 0: the geometry made (`CreateGeometry`), the count
/// added to the game's, a `BSCustomSplatterExtraData` (age 0, the duration, alpha 1, the count)
/// made and added to the node, the alpha and colour textures (each when given) set on the first
/// shape's property and the flare (when given, with HDR on) on the second's; the node attached to
/// the splatter root, its fade source the extra data's alpha, and the root updated with a default
/// `NiUpdateData`.
fn activate_alt(e: &mut Engine, count: u32, mults: [f32; 3], textures: [u32; 3]) {
    let [duration, size_mult, opacity_mult] = mults;
    let [alpha, color, flare] = textures;
    if e.mem.u8(SPLATTER_ENABLED) == 0 || count == 0 {
        return;
    }
    let node = e
        .call(CREATE_GEOMETRY, &args![count, size_mult, opacity_mult])
        .u32();
    let total = e.mem.u32(SPLATTER_COUNT).wrapping_add(count);
    e.mem.set_u32(SPLATTER_COUNT, total);
    let extra = e.with_stack(SPLATTER_DATA_SIZE, |e, data| {
        let data = data.addr();
        e.mem.set_f32(data, 0.0);
        e.mem.set_f32(data + 4, duration);
        e.mem.set_f32(data + 8, 1.0);
        e.mem.set_u32(data + 12, count);
        let made = e.call(NI_NEW, &args![SPLATTER_EXTRA_DATA_SIZE]).u32();
        e.call(SPLATTER_EXTRA_DATA, &args![made, data]).u32()
    });
    e.call(ADD_EXTRA_DATA, &args![node, extra]);
    let property = e.mem.u32(child(e, node, 0) + SHADER_PROPERTY);
    if alpha != 0 {
        set_texture(e, property, 0, alpha);
    }
    if color != 0 {
        set_texture(e, property, 1, color);
    }
    if e.mem.u8(IS_HDR) != 0 && flare != 0 {
        let property = e.mem.u32(child(e, node, 1) + SHADER_PROPERTY);
        set_texture(e, property, 0, flare);
    }
    let root = e.mem.u32(SPLATTER_ROOT);
    e.vcall(root, ATTACH_CHILD_SLOT, &args![node, 1u32]);
    e.call(
        SET_FADE_SOURCE_RECURSE,
        &args![node, extra + EXTRA_DATA_ALPHA],
    );
    let root = e.mem.u32(SPLATTER_ROOT);
    e.with_stack(UPDATE_DATA_SIZE, |e, data| {
        let data = data.addr();
        e.mem.set_f32(data, 0.0);
        for i in 0..5 {
            e.mem.set_u8(data + 4 + i, 0);
        }
        e.call(NI_UPDATE, &args![root, data]);
    });
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_utility.cpp:
// Cmd_TriggerScreenSplatterEx_Execute.
/// The three textures made from their paths (`CreateTextureImage`, none where it makes none), the
/// no-fade flag set from the last integer (0 when not given), then a splatter of the count,
/// duration, size and opacity with those textures ([`activate_alt`]); the result 1. A failed read:
/// the result 0, and the handler answers false.
fn trigger_screen_splatter_ex(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    let read = Read::of(e, &a);
    let paths = [4, 5, 6].map(|i| arg_in_buffer(e, &read, i, MAX_PATH, "TriggerScreenSplatterEx"));
    if !read.ok {
        a.set_result(e, 0.0);
        return handled(false);
    }
    let count = read.int(0, 0);
    let mults = [read.float(1, 0.0), read.float(2, 0.0), read.float(3, 0.0)];
    let no_fade = read.int(7, 0);
    let tes = e.mem.u32(TES);
    let room = 4 + MAX_PATH as u32;
    let textures = e.with_stack(3 * room, |e, block| {
        let mut textures = [0u32; 3];
        for (i, path) in paths.iter().enumerate() {
            let out = block.addr() + room * i as u32;
            let text = out + 4;
            e.mem.set_u32(out, 0);
            e.mem.write(text, path);
            e.mem.set_u8(text + path.len() as u32, 0);
            e.call(CREATE_TEXTURE_IMAGE, &args![tes, text, out, 0u32, 0u32]);
            textures[i] = e.mem.u32(out);
        }
        textures
    });
    e.mem.set_u8(NO_FADE, u8::from(no_fade != 0));
    activate_alt(e, count, mults, textures);
    a.set_result(e, 1.0);
    handled(true)
}

#[cfg(test)]
#[path = "visuals_tests.rs"]
mod tests;
