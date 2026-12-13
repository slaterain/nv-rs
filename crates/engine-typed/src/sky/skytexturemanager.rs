//! `SkyTask`: the task that asks for the sky's texture, and its description.

use engine_core::typed::leaf;
use engine_core::{entry, typed_call, AbiFn, Engine, Ptr};

use crate::scene;

/// The source file name `SkyTask::Run` passes to the scope local.
const SKY_TASK_SOURCE_FILE: u32 = 0x0104_f148;
/// `BSShaderManager::GetTexture` (`00b55840`, `cdecl`, five words).
const SHADER_MANAGER_GET_TEXTURE: u32 = 0x00b5_5840;
/// `QueuedFileEntry::GetDescription` (`00c3d0e0`, `thiscall`, `RET 0xc`) and `"skytask"`.
const QUEUED_FILE_ENTRY_GET_DESCRIPTION: u32 = 0x00c3_d0e0;
const TEXT_SKYTASK: u32 = 0x0104_f194;

// Typed from 0063fac0
/// `SkyTask::Run`: constructs its scope local (0x21, 1, the source file name, line 0x32),
/// then calls `BSShaderManager::GetTexture(0045cd60(this), 1, the name at +0x30, 1, 0)` and
/// destroys the local.
pub fn sky_task_run(e: &mut Engine, this: Ptr) {
    e.with_stack(4, |e, scope| {
        typed_call!(
            scene::FAMILY,
            0x0040_4eb0,
            scene::helpers::scope_enter(e, scope, 0x21u32, 1u8, SKY_TASK_SOURCE_FILE, 0x32u32)
        );
        let name = e.mem.u32(this.addr().wrapping_add(0x30));
        let texture = typed_call!(leaf::FAMILY, 0x0045_cd60, leaf::word_at_28(e, this));
        e.call(
            SHADER_MANAGER_GET_TEXTURE,
            &engine_core::args![texture, 1u32, name, 1u32, 0u32],
        );
        typed_call!(
            scene::FAMILY,
            0x0040_4ee0,
            scene::helpers::scope_leave(e, scope)
        );
    });
}

// Typed from 0063fb40
/// `SkyTask::GetDescription`: `QueuedFileEntry::GetDescription` with both words and
/// `"skytask"`, its answer passed on.
pub fn sky_task_get_description(e: &mut Engine, this: Ptr, buffer: u32, size: u32) -> u32 {
    e.call(
        QUEUED_FILE_ENTRY_GET_DESCRIPTION,
        &engine_core::args![this, buffer, size, TEXT_SKYTASK],
    )
    .u32()
}

pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0063_fac0, sky_task_run(Ptr)),
        entry!(0x0063_fb40, sky_task_get_description(Ptr, u32, u32) -> u32),
    ]
}
