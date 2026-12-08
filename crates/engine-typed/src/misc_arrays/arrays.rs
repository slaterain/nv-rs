//! The `NiTArray` and window array functions of `run_00869600.rs` (misc-016): the array
//! constructors and destructors, `SetAtGrow`, `SetSize`, the pointer-set bookkeeping, the
//! shut-down callback and the main window procedure.
//!
//! Each function keeps the translation's body; its calls of a function of this family go through
//! `typed_call!`, the rest by address with `e.call`.

use super::FAMILY;
use engine_core::ptr::Ptr;
use engine_core::typed::leaf;
use engine_core::types::NiTArray;
use engine_core::{args, entry, typed_call, Engine};

/// The five-constructor group: each runs a base body on `this` with its two stack words, then
/// stores a vtable (all four RTTI classes are `NiTObjectArray<...>` instances), except
/// `00869f00`, which stores its vtable first and then calls the shared body `006b3eb0`.
const REFERENCE_ARRAY_BODY: u32 = 0x0086_9aa0;
const BIPED_ANIM_ARRAY_BODY: u32 = 0x0086_9bf0;
const ANIMATION_ARRAY_BODY: u32 = 0x0086_9d40;
const TEMP_EFFECT_ARRAY_BODY: u32 = 0x0086_9e90;
const NAVMESH_ARRAY_BODY: u32 = 0x006b_3eb0;
const REFERENCE_OBJECT_VTABLE: u32 = 0x0108_27e8;
const BIPED_ANIM_OBJECT_VTABLE: u32 = 0x0108_27f8;
const ANIMATION_OBJECT_VTABLE: u32 = 0x0108_2808;
const TEMP_EFFECT_OBJECT_VTABLE: u32 = 0x0108_2818;
const NAVMESH_ARRAY_VTABLE: u32 = 0x0106_ba6c;
/// The `NiTArray<T, NiTNewInterface<T>>` vtables of this unit (RTTI
/// `NiTArray<TESObjectREFR*, ..>`, `NiTArray<BipedAnim*, ..>`,
/// `NiTArray<Animation*, ..>`, `NiTArray<NiPointer<BSTempEffect>, ..>`).
const ARRAY_VTABLE_REFERENCES: u32 = 0x0108_27f0;
const ARRAY_VTABLE_BIPED_ANIMS: u32 = 0x0108_2800;
const ARRAY_VTABLE_ANIMATIONS: u32 = 0x0108_2810;
const ARRAY_VTABLE_TEMP_EFFECTS: u32 = 0x0108_2820;
/// `00401000` / `00401030` (`cdecl`, one word): allocate / free a block.
const MEMORY_ALLOCATE: u32 = 0x0040_1000;
const MEMORY_FREE: u32 = 0x0040_1030;
/// `NiTNewInterface<NiPointer<NiAVObject>>::Allocate` (engine map,
/// `005e0ba0`, `cdecl`, one word: the count; the `NiPointer` arrays share it).
const POINTER_ARRAY_ALLOCATE: u32 = 0x005e_0ba0;
/// `NiPointer<BSTempEffect>::_vector_deleting_destructor_` (engine map,
/// `004b0220`, `cdecl`, one word: the array).
const POINTER_ARRAY_DELETE: u32 = 0x004b_0220;
/// `0060bef0` (`thiscall`, `RET 4`): resizes an `NiPointer` array to the
/// count in its one word (`NiTArray::SetSize` by its use, not confirmed).
const POINTER_ARRAY_SET_SIZE: u32 = 0x0060_bef0;
/// `0096ae90` (`thiscall`, `RET 8`): stores an element (index, element) of
/// a plain pointer array (`NiTArray::SetAt` by its use, not confirmed).
const ARRAY_SET_AT: u32 = 0x0096_ae90;
/// The function-local `static` empty element `00869870` compares with
/// (`011de95c`, 4 bytes) and the guard word whose bit 0 says it is made.
const EMPTY_ELEMENT: u32 = 0x011d_e95c;
const EMPTY_ELEMENT_GUARD: u32 = 0x011d_e960;
/// `00633c90` (`thiscall`, `RET 4`): constructs an `NiPointer` from the
/// pointer in its one word.
const POINTER_CONSTRUCT: u32 = 0x0063_3c90;
/// `_atexit` (`00ec658f`, `cdecl`) and the empty element's destructor
/// (`00fd8df0`) it is given.
const ATEXIT: u32 = 0x00ec_658f;
const EMPTY_ELEMENT_DESTRUCTOR: u32 = 0x00fd_8df0;
/// `00631820` (`thiscall`, `RET 4`): whether the pointer at `this` differs
/// from the one at its argument (true in `AL`).
const POINTER_DIFFERS: u32 = 0x0063_1820;
/// `004b0460` (`thiscall`, `RET 4`): whether the pointer at `this` equals
/// the one at its argument.
const POINTER_EQUALS: u32 = 0x004b_0460;
/// `NiPointer<..>::operator=` (engine map, `006e5cc0`, `RET 4`): assigns the
/// pointer at its argument to the one at `this`.
const POINTER_ASSIGN: u32 = 0x006e_5cc0;
/// `009ad610` (`thiscall`, plain `RET`): the object
/// `0086a050` asks for its float.
const OBJECT_OF: u32 = 0x009a_d610;
/// The `Main` singleton (`011dea0c`, `Main*`; `0086a0a0` reads it at every
/// use).
const MAIN: u32 = 0x011d_ea0c;
/// Import slots of `DefWindowProcA` (4 words) and `ShowCursor` (1 word).
const DEF_WINDOW_PROC: u32 = 0x00fd_f2e0;
const SHOW_CURSOR: u32 = 0x00fd_f2ac;
/// The flag `0086a0a0` sets on `WM_NCACTIVATE` with a zero `wParam`.
const NC_DEACTIVATED: u32 = 0x011d_eef4;
/// Whether the window procedure has shown the cursor (`ShowCursor(1)`) over
/// the non-client area.
const CURSOR_SHOWN: u32 = 0x011a_3014;
/// `Main::SetActive` (engine map, `00871c90`, `RET 4`).
const MAIN_SET_ACTIVE: u32 = 0x0087_1c90;
/// `00877720` (`thiscall` on `Main`, plain `RET`): a pointer
/// the window procedure tests and hands to `00a23c00`.
const MAIN_INTERFACE_OBJECT: u32 = 0x0087_7720;
/// `00a23c00` (`thiscall`, `RET 4`).
const ACTIVATE_TARGET: u32 = 0x00a2_3c00;
/// `004f1540` (`thiscall` on `Main`, plain `RET`): tested on deactivation.
const MAIN_CAN_LEAVE: u32 = 0x004f_1540;
/// `0070ec00` (plain `RET`, no stack words): tested on deactivation.
const MENU_IS_OPEN: u32 = 0x0070_ec00;
/// `Tile::GetMenuByClass` (engine map, `00a09030`, `cdecl`, one word).
const GET_MENU_BY_CLASS: u32 = 0x00a0_9030;
/// `Interface::QueueMenuCreate` (engine map, `00709470`, `cdecl`, 6 words).
const QUEUE_MENU_CREATE: u32 = 0x0070_9470;
const HUD_SYSTEM: u32 = 0x011d_eb30;
/// `00871d10` (`thiscall` on `Main`, `RET 8`): the mouse
/// position (x, y) of `WM_MOUSEMOVE`; true when it handled it.
const MAIN_MOUSE_MOVE: u32 = 0x0087_1d10;
/// `004bc3f0` (plain `RET`, no stack words): tested on
/// `WM_WINDOWPOSCHANGED`.
const WINDOW_POSITION_TRACKED: u32 = 0x004b_c3f0;
/// `004dc6e0` (`cdecl`, two words): given the new window
/// position (`WINDOWPOS::x`, `y`).
const WINDOW_MOVED: u32 = 0x004d_c6e0;
/// `00446e10` (plain `RET`, no stack words): tested when `004bc3f0` is 0.
const WINDOW_NEEDS_LAYOUT: u32 = 0x0044_6e10;
/// `005b6cb0` (`thiscall` on `Main`, plain `RET`): run on `WM_DESTROY`.
const MAIN_ON_DESTROY: u32 = 0x005b_6cb0;
/// `004dc1e0` (plain `RET`): the renderer's window handle,
/// compared on `WM_ERASEBKGND`.
const RENDERER_WINDOW: u32 = 0x004d_c1e0;
/// `004b7210` / `004b71d0` (plain `RET`): run and tested
/// on `WM_SYSCOMMAND`.
const SYSCOMMAND_UPDATE: u32 = 0x004b_7210;
const SYSCOMMAND_ALLOWED: u32 = 0x004b_71d0;
/// The callees of the shut-down callback `00869f30`, in its order.
const MODEL_LOADER_INSTANCE: u32 = 0x0043_c4b0;
const MODEL_LOADER_SHUTDOWN: u32 = 0x0048_3710;
const SAVE_SYSTEM_SHUTDOWN: u32 = 0x0086_7090;
/// The `IOManager` pointer (`01202d98`) and its calls `00c3e310`,
/// `00877d30`, `00c3e340`.
const IO_MANAGER: u32 = 0x0120_2d98;
const IO_MANAGER_OPEN: u32 = 0x00c3_e310;
const IO_MANAGER_FLUSH: u32 = 0x0087_7d30;
const IO_MANAGER_CLOSE: u32 = 0x00c3_e340;
/// The object at `011c3b3c` and its call `00449030`.
const SOUND_SYSTEM: u32 = 0x011c_3b3c;
const SOUND_SYSTEM_STOP: u32 = 0x0044_9030;
/// `00aff100` (no argument): an instance; `00b01130` runs on it, then its
/// vtable `+8`.
const AUDIO_SYSTEM_INSTANCE: u32 = 0x00af_f100;
const AUDIO_SYSTEM_UPDATE: u32 = 0x00b0_1130;
/// `FalloutAudioMedia::MediaClose` (`008304a0`), `0082f9c0`,
/// `BSAudio::QInstance` (`00453a70`), `0078d050`, `0070ad30`,
/// `BSTaskletManager::QInstance` (`00b00a00`): all without arguments.
const MEDIA_CLOSE: u32 = 0x0083_04a0;
const AUDIO_MEDIA_SECOND_STEP: u32 = 0x0082_f9c0;
const AUDIO_INSTANCE: u32 = 0x0045_3a70;
const LOADING_MENU_STEP: u32 = 0x0078_d050;
const INTERFACE_UPDATE: u32 = 0x0070_ad30;
const TASKLET_MANAGER_INSTANCE: u32 = 0x00b0_0a00;

// Typed from 0086a020
pub fn fn_0086a020(e: &mut Engine) -> u32 {
    if e.call(MODEL_LOADER_INSTANCE, &args![]).u32() != 0 {
        let loader = e.call(MODEL_LOADER_INSTANCE, &args![]).u32();
        e.vcall(loader, 0x8c, &args![]);
    }
    0
}

// Typed from 00869e10
pub fn fn_00869e10(e: &mut Engine, this: Ptr) {
    e.call(0x0086_9e30, &args![this]);
}

// Typed from 00869c60
pub fn fn_00869c60(e: &mut Engine, this: Ptr, first: u32, second: u32) -> Ptr {
    e.call(ANIMATION_ARRAY_BODY, &args![this, first, second]);
    e.mem.set_u32(this.addr(), ANIMATION_OBJECT_VTABLE);
    this
}

// Typed from 00869b10
pub fn fn_00869b10(e: &mut Engine, this: Ptr, first: u32, second: u32) -> Ptr {
    e.call(BIPED_ANIM_ARRAY_BODY, &args![this, first, second]);
    e.mem.set_u32(this.addr(), BIPED_ANIM_OBJECT_VTABLE);
    this
}

// Typed from 00869de0
pub fn fn_00869de0(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(FAMILY, 0x0086_9e10, fn_00869e10(e, this));
    if flags & 1 != 0 {
        e.call(MEMORY_FREE, &args![this]);
    }
    this
}

// Typed from 00869bc0
pub fn fn_00869bc0(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(FAMILY, 0x0086_9b90, fn_00869b90(e, this));
    if flags & 1 != 0 {
        e.call(MEMORY_FREE, &args![this]);
    }
    this
}

// Typed from 00869680
pub fn fn_00869680(e: &mut Engine, this: Ptr<NiTArray>, index: u32, element: Ptr) -> u32 {
    let max = u32::from(e.get(this, NiTArray::m_usMaxSize));
    if index >= max {
        let grow_by = u32::from(e.get(this, NiTArray::m_usGrowBy));
        e.call(
            POINTER_ARRAY_SET_SIZE,
            &args![this, grow_by.wrapping_add(index)],
        );
    }
    typed_call!(FAMILY, 0x0086_9870, fn_00869870(e, this, index, element));
    index
}

// Typed from 0086a0a0
pub fn fn_0086a0a0(e: &mut Engine, window: u32, message: u32, wparam: u32, lparam: u32) -> u32 {
    match message {
        0x281 => default_window_proc(e, window, message, wparam, 0),
        0x6 => {
            let state = wparam & 0xffff;
            if state == 0 {
                deactivate(e);
            } else if state <= 2 && (wparam >> 16) & 0xffff == 0 && e.global::<u32>(MAIN) != 0 {
                let main = e.global::<u32>(MAIN);
                e.call(MAIN_SET_ACTIVE, &args![main, 1u32]);
                let main = e.global::<u32>(MAIN);
                let target = e.call(MAIN_INTERFACE_OBJECT, &args![main]).u32();
                e.call(ACTIVATE_TARGET, &args![target, 0u32]);
            }
            0
        }
        0x86 => {
            if wparam == 0 {
                e.set_global(NC_DEACTIVATED, 1u8);
            }
            default_window_proc(e, window, message, wparam, lparam)
        }
        0x84 => {
            let hit = default_window_proc(e, window, message, wparam, lparam);
            if e.global::<u32>(MAIN) != 0 {
                let main = e.global::<u32>(MAIN);
                if e.call(MAIN_INTERFACE_OBJECT, &args![main]).u32() != 0 {
                    if hit != 1 {
                        if e.global::<u8>(CURSOR_SHOWN) == 0 {
                            e.call(SHOW_CURSOR, &args![1u32]);
                            e.set_global(CURSOR_SHOWN, 1u8);
                        }
                    } else if e.global::<u8>(CURSOR_SHOWN) != 0 {
                        while e.call(SHOW_CURSOR, &args![0u32]).i32() > 0 {}
                        e.set_global(CURSOR_SHOWN, 0u8);
                    }
                }
            }
            hit
        }
        0x200 => {
            let main = e.global::<u32>(MAIN);
            let handled = e
                .call(
                    MAIN_MOUSE_MOVE,
                    &args![main, lparam & 0xffff, (lparam >> 16) & 0xffff],
                )
                .bool();
            if handled {
                0
            } else {
                default_window_proc(e, window, message, wparam, lparam)
            }
        }
        0x5 | 0x105 => 0,
        0x47 => {
            if e.call(WINDOW_POSITION_TRACKED, &args![]).u32() != 0 {
                let x = e.mem.u32(lparam.wrapping_add(8));
                let y = e.mem.u32(lparam.wrapping_add(0xc));
                e.call(WINDOW_MOVED, &args![x, y]);
            } else if !e.call(WINDOW_NEEDS_LAYOUT, &args![]).bool() {
                return 0;
            }
            default_window_proc(e, window, message, wparam, lparam)
        }
        0x2 => {
            if e.global::<u32>(MAIN) != 0 {
                let main = e.global::<u32>(MAIN);
                e.call(MAIN_ON_DESTROY, &args![main]);
            }
            default_window_proc(e, window, message, wparam, lparam)
        }
        0x14 => {
            if e.call(RENDERER_WINDOW, &args![]).u32() == window {
                return 1;
            }
            default_window_proc(e, window, message, wparam, lparam)
        }
        0x112 => {
            e.call(SYSCOMMAND_UPDATE, &args![]);
            if e.call(SYSCOMMAND_ALLOWED, &args![]).bool() {
                let command = wparam & 0xffff;
                if command == 0xf140 || command == 0xf170 {
                    return 1;
                }
            }
            default_window_proc(e, window, message, wparam, lparam)
        }
        _ => default_window_proc(e, window, message, wparam, lparam),
    }
}

// Typed from 00869e60
pub fn fn_00869e60(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(FAMILY, 0x0086_9e30, fn_00869e30(e, this));
    if flags & 1 != 0 {
        e.call(MEMORY_FREE, &args![this]);
    }
    this
}

// Typed from 00869b90
pub fn fn_00869b90(e: &mut Engine, this: Ptr) {
    destruct_array(e, this, ARRAY_VTABLE_BIPED_ANIMS);
}

// Typed from 00869d40
pub fn fn_00869d40(
    e: &mut Engine,
    this: Ptr<NiTArray>,
    max_size: u32,
    grow_by: u32,
) -> Ptr<NiTArray> {
    construct_array(e, this, max_size, grow_by, ARRAY_VTABLE_ANIMATIONS, false)
}

// Typed from 00869c90
pub fn fn_00869c90(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(FAMILY, 0x0086_9cc0, fn_00869cc0(e, this));
    if flags & 1 != 0 {
        e.call(MEMORY_FREE, &args![this]);
    }
    this
}

// Typed from 008699f0
pub fn fn_008699f0(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(FAMILY, 0x0086_9a20, fn_00869a20(e, this));
    if flags & 1 != 0 {
        e.call(MEMORY_FREE, &args![this]);
    }
    this
}

// Typed from 00869e30
pub fn fn_00869e30(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), ARRAY_VTABLE_TEMP_EFFECTS);
    let base = e.mem.u32(this.addr().wrapping_add(4));
    e.call(POINTER_ARRAY_DELETE, &args![base]);
}

// Typed from 00869e90
pub fn fn_00869e90(
    e: &mut Engine,
    this: Ptr<NiTArray>,
    max_size: u32,
    grow_by: u32,
) -> Ptr<NiTArray> {
    construct_array(e, this, max_size, grow_by, ARRAY_VTABLE_TEMP_EFFECTS, true)
}

// Typed from 00869a20
pub fn fn_00869a20(e: &mut Engine, this: Ptr) {
    e.call(0x0086_9a40, &args![this]);
}

// Typed from 00869f30
pub fn fn_00869f30(e: &mut Engine, kind: u32) {
    if kind != 2 {
        return;
    }
    if e.call(MODEL_LOADER_INSTANCE, &args![]).u32() != 0 {
        let loader = e.call(MODEL_LOADER_INSTANCE, &args![]).u32();
        e.call(MODEL_LOADER_SHUTDOWN, &args![loader]);
    }
    e.call(SAVE_SYSTEM_SHUTDOWN, &args![]);
    if e.global::<u32>(IO_MANAGER) != 0 {
        let io = e.global::<u32>(IO_MANAGER);
        e.call(IO_MANAGER_OPEN, &args![io]);
    }
    let object = e.global::<u32>(SOUND_SYSTEM);
    e.call(SOUND_SYSTEM_STOP, &args![object]);
    let io = e.global::<u32>(IO_MANAGER);
    e.call(IO_MANAGER_FLUSH, &args![io]);
    let io = e.global::<u32>(IO_MANAGER);
    e.call(IO_MANAGER_CLOSE, &args![io]);
    let instance = e.call(AUDIO_SYSTEM_INSTANCE, &args![]).u32();
    e.call(AUDIO_SYSTEM_UPDATE, &args![instance]);
    let instance = e.call(AUDIO_SYSTEM_INSTANCE, &args![]).u32();
    e.vcall(instance, 8, &args![]);
    e.call(MEDIA_CLOSE, &args![]);
    e.call(AUDIO_MEDIA_SECOND_STEP, &args![]);
    let audio = e.call(AUDIO_INSTANCE, &args![]).u32();
    e.vcall(audio, 8, &args![]);
    e.call(LOADING_MENU_STEP, &args![]);
    e.call(INTERFACE_UPDATE, &args![]);
    let tasklets = e.call(TASKLET_MANAGER_INSTANCE, &args![]).u32();
    e.vcall(tasklets, 8, &args![]);
    if e.global::<u32>(IO_MANAGER) != 0 {
        let io = e.global::<u32>(IO_MANAGER);
        e.call(IO_MANAGER_OPEN, &args![io]);
    }
}

// Typed from 008699c0
pub fn fn_008699c0(e: &mut Engine, this: Ptr, first: u32, second: u32) -> Ptr {
    e.call(REFERENCE_ARRAY_BODY, &args![this, first, second]);
    e.mem.set_u32(this.addr(), REFERENCE_OBJECT_VTABLE);
    this
}

// Typed from 00869d10
pub fn fn_00869d10(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(FAMILY, 0x0086_9ce0, fn_00869ce0(e, this));
    if flags & 1 != 0 {
        e.call(MEMORY_FREE, &args![this]);
    }
    this
}

// Typed from 00869600
pub fn fn_00869600(e: &mut Engine, this: Ptr) -> u32 {
    let count = e.mem.u32(this.addr().wrapping_add(0xc));
    if count > 0x800 {
        count.wrapping_sub(0x400)
    } else {
        count >> 1
    }
}

// Typed from 008696e0
pub fn fn_008696e0(e: &mut Engine, this: Ptr<NiTArray>, new_max: u32) {
    if new_max == u32::from(e.get(this, NiTArray::m_usMaxSize)) {
        return;
    }
    let slot = |e: &Engine, index: u16| {
        e.get(this, NiTArray::m_pBase)
            .wrapping_add(u32::from(index).wrapping_mul(4))
    };
    if new_max < u32::from(e.get(this, NiTArray::m_usSize)) {
        let mut index = new_max as u16;
        while index < e.get(this, NiTArray::m_usSize) {
            let at = slot(e, index);
            if e.mem.u32(at) != 0 {
                e.mem.set_u32(at, 0);
                let count = e.get(this, NiTArray::m_usESize);
                e.set(this, NiTArray::m_usESize, count.wrapping_sub(1));
            }
            index = index.wrapping_add(1);
        }
        e.set(this, NiTArray::m_usSize, new_max as u16);
    }
    let old = e.get(this, NiTArray::m_pBase);
    e.set(this, NiTArray::m_usMaxSize, new_max as u16);
    if new_max != 0 {
        let max = u32::from(e.get(this, NiTArray::m_usMaxSize));
        let base = typed_call!(FAMILY, 0x0086_9840, fn_00869840(e, max));
        e.set(this, NiTArray::m_pBase, base);
        let mut index = 0u16;
        while index < e.get(this, NiTArray::m_usSize) {
            let value = e
                .mem
                .u32(old.wrapping_add(u32::from(index).wrapping_mul(4)));
            let at = slot(e, index);
            e.mem.set_u32(at, value);
            index = index.wrapping_add(1);
        }
        let mut index = e.get(this, NiTArray::m_usSize);
        while index < e.get(this, NiTArray::m_usMaxSize) {
            let at = slot(e, index);
            e.mem.set_u32(at, 0);
            index = index.wrapping_add(1);
        }
    } else {
        e.set(this, NiTArray::m_pBase, 0);
    }
    typed_call!(FAMILY, 0x0086_96c0, fn_008696c0(e, old));
}

// Typed from 00869b40
pub fn fn_00869b40(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(FAMILY, 0x0086_9b70, fn_00869b70(e, this));
    if flags & 1 != 0 {
        e.call(MEMORY_FREE, &args![this]);
    }
    this
}

// Typed from 00869aa0
pub fn fn_00869aa0(
    e: &mut Engine,
    this: Ptr<NiTArray>,
    max_size: u32,
    grow_by: u32,
) -> Ptr<NiTArray> {
    construct_array(e, this, max_size, grow_by, ARRAY_VTABLE_REFERENCES, false)
}

// Typed from 00869cc0
pub fn fn_00869cc0(e: &mut Engine, this: Ptr) {
    e.call(0x0086_9ce0, &args![this]);
}

// Typed from 00869840
pub fn fn_00869840(e: &mut Engine, count: u32) -> u32 {
    let bytes = u64::from(count) * 4;
    let size = if bytes > u64::from(u32::MAX) {
        u32::MAX
    } else {
        bytes as u32
    };
    e.call(MEMORY_ALLOCATE, &args![size]).u32()
}

// Typed from 00869b70
pub fn fn_00869b70(e: &mut Engine, this: Ptr) {
    e.call(0x0086_9b90, &args![this]);
}

// Typed from 00869a40
pub fn fn_00869a40(e: &mut Engine, this: Ptr) {
    destruct_array(e, this, ARRAY_VTABLE_REFERENCES);
}

// Typed from 00869db0
pub fn fn_00869db0(e: &mut Engine, this: Ptr, first: u32, second: u32) -> Ptr {
    e.call(TEMP_EFFECT_ARRAY_BODY, &args![this, first, second]);
    e.mem.set_u32(this.addr(), TEMP_EFFECT_OBJECT_VTABLE);
    this
}

// Typed from 008696c0
pub fn fn_008696c0(e: &mut Engine, block: u32) {
    e.call(MEMORY_FREE, &args![block]);
}

// Typed from 00869bf0
pub fn fn_00869bf0(
    e: &mut Engine,
    this: Ptr<NiTArray>,
    max_size: u32,
    grow_by: u32,
) -> Ptr<NiTArray> {
    construct_array(e, this, max_size, grow_by, ARRAY_VTABLE_BIPED_ANIMS, false)
}

// Typed from 00869f00
pub fn fn_00869f00(e: &mut Engine, this: Ptr, first: u32, second: u32) -> Ptr {
    e.mem.set_u32(this.addr(), NAVMESH_ARRAY_VTABLE);
    e.call(NAVMESH_ARRAY_BODY, &args![this, first, second]);
    this
}

// Typed from 00869640
pub fn fn_00869640(e: &mut Engine, this: Ptr<NiTArray>, index: u32, element: u32) -> u32 {
    let max = u32::from(e.get(this, NiTArray::m_usMaxSize));
    if index >= max {
        let grow_by = u32::from(e.get(this, NiTArray::m_usGrowBy));
        typed_call!(
            FAMILY,
            0x0086_96e0,
            fn_008696e0(e, this, grow_by.wrapping_add(index))
        );
    }
    e.call(ARRAY_SET_AT, &args![this, index, element]);
    index
}

// Typed from 0086a460
pub fn fn_0086a460(e: &mut Engine, this: Ptr) -> u8 {
    e.mem.u8(this.addr().wrapping_add(3))
}

// Typed from 00869870
pub fn fn_00869870(e: &mut Engine, this: Ptr<NiTArray>, index: u32, element: Ptr) {
    if e.global::<u32>(EMPTY_ELEMENT_GUARD) & 1 == 0 {
        let guard = e.global::<u32>(EMPTY_ELEMENT_GUARD);
        e.set_global(EMPTY_ELEMENT_GUARD, guard | 1);
        e.call(POINTER_CONSTRUCT, &args![EMPTY_ELEMENT, 0u32]);
        e.call(ATEXIT, &args![EMPTY_ELEMENT_DESTRUCTOR]);
    }
    let slot = |e: &Engine| {
        e.get(this, NiTArray::m_pBase)
            .wrapping_add(index.wrapping_mul(4))
    };
    if index >= u32::from(e.get(this, NiTArray::m_usSize)) {
        e.set(this, NiTArray::m_usSize, index.wrapping_add(1) as u16);
        if e.call(POINTER_DIFFERS, &args![element, EMPTY_ELEMENT])
            .bool()
        {
            let count = e.get(this, NiTArray::m_usESize);
            e.set(this, NiTArray::m_usESize, count.wrapping_add(1));
        }
    } else if e
        .call(POINTER_DIFFERS, &args![element, EMPTY_ELEMENT])
        .bool()
    {
        let old = slot(e);
        if e.call(POINTER_EQUALS, &args![old, EMPTY_ELEMENT]).bool() {
            let count = e.get(this, NiTArray::m_usESize);
            e.set(this, NiTArray::m_usESize, count.wrapping_add(1));
        }
    } else {
        let old = slot(e);
        if e.call(POINTER_DIFFERS, &args![old, EMPTY_ELEMENT]).bool() {
            let count = e.get(this, NiTArray::m_usESize);
            e.set(this, NiTArray::m_usESize, count.wrapping_sub(1));
        }
    }
    let target = slot(e);
    e.call(POINTER_ASSIGN, &args![target, element]);
}

// Typed from 00869a70
pub fn fn_00869a70(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(FAMILY, 0x0086_9a40, fn_00869a40(e, this));
    if flags & 1 != 0 {
        e.call(MEMORY_FREE, &args![this]);
    }
    this
}

// Typed from 00869ce0
pub fn fn_00869ce0(e: &mut Engine, this: Ptr) {
    destruct_array(e, this, ARRAY_VTABLE_ANIMATIONS);
}

fn construct_array(
    e: &mut Engine,
    this: Ptr<NiTArray>,
    max_size: u32,
    grow_by: u32,
    vtable: u32,
    pointer_array: bool,
) -> Ptr<NiTArray> {
    e.mem.set_u32(this.addr(), vtable);
    e.set(this, NiTArray::m_usMaxSize, max_size as u16);
    e.set(this, NiTArray::m_usGrowBy, grow_by as u16);
    e.set(this, NiTArray::m_usSize, 0);
    e.set(this, NiTArray::m_usESize, 0);
    if e.get(this, NiTArray::m_usMaxSize) != 0 {
        let max = u32::from(e.get(this, NiTArray::m_usMaxSize));
        let base = if pointer_array {
            e.call(POINTER_ARRAY_ALLOCATE, &args![max]).u32()
        } else {
            typed_call!(FAMILY, 0x0086_9840, fn_00869840(e, max))
        };
        e.set(this, NiTArray::m_pBase, base);
    } else {
        e.set(this, NiTArray::m_pBase, 0);
    }
    this
}

fn destruct_array(e: &mut Engine, this: Ptr, vtable: u32) {
    e.mem.set_u32(this.addr(), vtable);
    let base = e.mem.u32(this.addr().wrapping_add(4));
    typed_call!(FAMILY, 0x0086_96c0, fn_008696c0(e, base));
}

fn default_window_proc(e: &mut Engine, window: u32, message: u32, wparam: u32, lparam: u32) -> u32 {
    e.call(DEF_WINDOW_PROC, &args![window, message, wparam, lparam])
        .u32()
}

fn deactivate(e: &mut Engine) {
    if e.global::<u32>(MAIN) == 0 {
        return;
    }
    let main = e.global::<u32>(MAIN);
    if typed_call!(FAMILY, 0x0086_a460, fn_0086a460(e, Ptr::new(main))) == 0 {
        return;
    }
    let main = e.global::<u32>(MAIN);
    if e.call(MAIN_CAN_LEAVE, &args![main]).bool()
        && !e.call(MENU_IS_OPEN, &args![]).bool()
        && e.call(GET_MENU_BY_CLASS, &args![0x3f5u32]).u32() == 0
        && e.call(GET_MENU_BY_CLASS, &args![0x3efu32]).u32() == 0
    {
        e.call(
            QUEUE_MENU_CREATE,
            &args![6u32, 0u32, 0u32, 0u32, 1u32, 0u32],
        );
    }
    if e.global::<u32>(MAIN) != 0
        && typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, HUD_SYSTEM)) == 0
    {
        let main = e.global::<u32>(MAIN);
        e.call(MAIN_SET_ACTIVE, &args![main, 0u32]);
    }
}

/// The family's functions in this file, by exe address.
pub fn funcs() -> Vec<(u32, engine_core::AbiFn)> {
    vec![
        entry!(0x0086_99f0, fn_008699f0(Ptr, u32) -> Ptr),
        entry!(0x0086_9a70, fn_00869a70(Ptr, u32) -> Ptr),
        entry!(0x0086_9b40, fn_00869b40(Ptr, u32) -> Ptr),
        entry!(0x0086_9bc0, fn_00869bc0(Ptr, u32) -> Ptr),
        entry!(0x0086_9c90, fn_00869c90(Ptr, u32) -> Ptr),
        entry!(0x0086_9d10, fn_00869d10(Ptr, u32) -> Ptr),
        entry!(0x0086_9de0, fn_00869de0(Ptr, u32) -> Ptr),
        entry!(0x0086_9e60, fn_00869e60(Ptr, u32) -> Ptr),
        entry!(0x0086_9f30, fn_00869f30(u32)),
        entry!(0x0086_a020, fn_0086a020() -> u32),
        entry!(0x0086_9600, fn_00869600(Ptr) -> u32),
        entry!(0x0086_9640, fn_00869640(Ptr<NiTArray>, u32, u32) -> u32),
        entry!(0x0086_9680, fn_00869680(Ptr<NiTArray>, u32, Ptr) -> u32),
        entry!(0x0086_96c0, fn_008696c0(u32)),
        entry!(0x0086_96e0, fn_008696e0(Ptr<NiTArray>, u32)),
        entry!(0x0086_9840, fn_00869840(u32) -> u32),
        entry!(0x0086_9870, fn_00869870(Ptr<NiTArray>, u32, Ptr)),
        entry!(0x0086_9a40, fn_00869a40(Ptr)),
        entry!(
            0x0086_9aa0,
            fn_00869aa0(Ptr<NiTArray>, u32, u32) -> Ptr<NiTArray>
        ),
        entry!(0x0086_9b90, fn_00869b90(Ptr)),
        entry!(
            0x0086_9bf0,
            fn_00869bf0(Ptr<NiTArray>, u32, u32) -> Ptr<NiTArray>
        ),
        entry!(0x0086_9ce0, fn_00869ce0(Ptr)),
        entry!(
            0x0086_9d40,
            fn_00869d40(Ptr<NiTArray>, u32, u32) -> Ptr<NiTArray>
        ),
        entry!(0x0086_9e30, fn_00869e30(Ptr)),
        entry!(
            0x0086_9e90,
            fn_00869e90(Ptr<NiTArray>, u32, u32) -> Ptr<NiTArray>
        ),
        entry!(0x0086_a0a0, fn_0086a0a0(u32, u32, u32, u32) -> u32),
        entry!(0x0086_a460, fn_0086a460(Ptr) -> u8),
        entry!(0x0086_9a20, fn_00869a20(Ptr)),
        entry!(0x0086_9b70, fn_00869b70(Ptr)),
        entry!(0x0086_9cc0, fn_00869cc0(Ptr)),
        entry!(0x0086_9e10, fn_00869e10(Ptr)),
        entry!(0x0086_99c0, fn_008699c0(Ptr, u32, u32) -> Ptr),
        entry!(0x0086_9b10, fn_00869b10(Ptr, u32, u32) -> Ptr),
        entry!(0x0086_9c60, fn_00869c60(Ptr, u32, u32) -> Ptr),
        entry!(0x0086_9db0, fn_00869db0(Ptr, u32, u32) -> Ptr),
        entry!(0x0086_9f00, fn_00869f00(Ptr, u32, u32) -> Ptr),
    ]
}
