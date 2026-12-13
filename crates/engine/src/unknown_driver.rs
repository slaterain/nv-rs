//! The fixes row "shaders on unknown graphics drivers" at the shader manager's set-up from the
//! device (`00b4f710`, [`fn_00b4f710`]). The original picks its shader profile from the driver
//! name's prefix, `ati`, `nv` or `ig`, and only then sets `011f94a6`, the byte without which
//! `BSShaderManager::GetShader` never makes shader 0x1d. Any other driver (Microsoft's software
//! renderer `d3d10warp.dll` on machines without a graphics card, virtual machines, Windows on ARM)
//! keeps level 2 with that byte clear, and the first NPC hair (`FaceGenHairNoHat`, whose shader
//! property hands `PrepareGeometry` a replacement wanting shader 0x1d) gets no shader: the game
//! stops on the null shader in `BSShaderManager::PrepareObject` (#1344). With the row such a
//! driver is set up as the exe's `"ig"` (Intel) profile: the translation runs unchanged, given the
//! exe's own `"ig"` string as the driver name. A known driver, or a missing name, goes through as it
//! is. Row off: nothing is registered, the exe's path.

use crate::units::bsshader::bsshadermanager::fn_00b4f710;
use engine_core::{entry, Engine, Ptr};

/// `"ig"`, the exe's own driver prefix string that `00b4f710` compares with.
const PREFIX_IG_010A947C: u32 = 0x010a_947c;

/// The driver prefixes `00b4f710` knows, compared without case as its `_strnicmp` does.
const KNOWN_PREFIXES: [&[u8]; 3] = [b"ati", b"nv", b"ig"];

/// The row on for `e`'s run: the set-up at `00b4f710`.
pub fn install(e: &mut Engine) {
    let (at, f) = entry!(0x00b4_f710, set_up_00b4f710(u32, u32, u8, Ptr, Ptr, i32));
    e.register(at, f);
}

/// `00b4f710` with an unknown driver name replaced by `"ig"`.
fn set_up_00b4f710(
    e: &mut Engine,
    pixel_shader_version: u32,
    vertex_shader_version: u32,
    force_1x_shaders: u8,
    device_name: Ptr,
    driver_name: Ptr,
    max_ps_instructions: i32,
) {
    let driver_name = if !device_name.is_null()
        && !driver_name.is_null()
        && !is_known_driver(&e.mem.cstr(driver_name.addr()))
    {
        Ptr::new(PREFIX_IG_010A947C)
    } else {
        driver_name
    };
    fn_00b4f710(
        e,
        pixel_shader_version,
        vertex_shader_version,
        force_1x_shaders,
        device_name,
        driver_name,
        max_ps_instructions,
    );
}

/// Whether `00b4f710` knows the driver `name` (starts with `ati`, `nv` or `ig`, any case).
fn is_known_driver(name: &[u8]) -> bool {
    KNOWN_PREFIXES.iter().any(|prefix| {
        name.len() >= prefix.len() && name[..prefix.len()].eq_ignore_ascii_case(prefix)
    })
}

#[cfg(test)]
mod tests {
    use super::is_known_driver;

    #[test]
    fn the_exe_s_three_driver_prefixes_are_known() {
        assert!(is_known_driver(b"aticfx32.dll"));
        assert!(is_known_driver(b"nvd3dum.dll"));
        assert!(is_known_driver(b"igdumdim32.dll"));
        assert!(is_known_driver(b"NVD3DUM.DLL"));
    }

    #[test]
    fn software_vm_and_arm_drivers_are_unknown() {
        assert!(!is_known_driver(b"d3d10warp.dll"));
        assert!(!is_known_driver(b"vm3dum.dll"));
        assert!(!is_known_driver(b"qcdx11arm64xum.dll"));
        assert!(!is_known_driver(b"n"));
        assert!(!is_known_driver(b""));
    }
}
