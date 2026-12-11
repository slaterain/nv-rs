//! The `Sky` constructor and flag setter the linker placed before the rest of the sky, and
//! the two helpers that keep the low 31 bits of a word at `+0x18`.

use engine_core::typed::leaf;
use engine_core::{args, entry, typed_call, AbiFn, Engine, Ptr};

use super::{pointer_make, pointer_set, FAMILY};
use crate::{crt, dispatch, game_update};

/// `Sky::vftable` (`0104edec`).
const SKY_VTABLE: u32 = 0x0104_edec;
/// The `NiColor` element constructor of `clouds.cpp` (`00633e00`) the sky colours' array
/// is made with.
const COLOR_ELEMENT_CONSTRUCT: u32 = 0x0063_3e00;
/// The `float` constants the constructor loads: `01017b78` (`fCurrentGameHour`),
/// `01018f7c` (`fHighNoon`) and `0104ede4` (the `float` at +0x130).
const INITIAL_GAME_HOUR: u32 = 0x0101_7b78;
const INITIAL_HIGH_NOON: u32 = 0x0101_8f7c;
const INITIAL_FLOAT_130: u32 = 0x0104_ede4;
/// The `NiColor` every sky colour starts as (`011a9b7c`, three words).
const INITIAL_COLOR: u32 = 0x011a_9b7c;
/// The sound list's constructor (`0096a2d0`; 8 bytes).
const LIST_CONSTRUCT: u32 = 0x0096_a2d0;
/// The setting (`011ccca8`) whose `float` (`00403e20`) is the initial `+0x10c`.
const SUN_GLARE_SETTING: u32 = 0x011c_cca8;

/// The float at `address`, its bits quieted.
fn float_from(e: &Engine, address: u32) -> u32 {
    engine_core::x87::x87_quiet_bits(e.mem.u32(address))
}

// Typed from 00639d40
/// `Sky::Sky`: the vtable; `spRoot` and `spMoonsRoot` constructed from 0; the ten
/// `SkyColor`s constructed (`00633e00`), `WaterFogColor` and `SunSpecularColor` built as
/// (0, 0, 0); no components (`+0x20` to `+0x38`); both roots assigned 0; `fCurrentGameHour`
/// from `01017b78`; mode 4; no climate or weathers; `fLastWeatherUpdate` 0; no image-space
/// instances; every sky colour and `SunSpecularColor` from `011a9b7c`; `fWindSpeed` 0, the
/// `float` at +0xd0 1, `fCurrentWeatherPct` 1, `+0x110` 0; a new sound list (8 bytes;
/// 0 when the allocation fails) as `pSkySoundList`; `fFlash` 0, no moon phase update;
/// `+0x10c` from the setting at `011ccca8`; no flags, then flag 0x20 set (`0063a030`);
/// `fHighNoon` from `01018f7c`, `+0x130` from `0104ede4`, `+0x134` 0. Answers `this`.
pub fn sky_construct(e: &mut Engine, this: Ptr) -> Ptr {
    let base = this.addr();
    e.mem.set_u32(base, SKY_VTABLE);
    pointer_make(e, base + 4);
    pointer_make(e, base + 8);
    typed_call!(
        dispatch::FAMILY,
        0x0040_1050,
        dispatch::math::construct_array(e, base + 0x3c, 0xcu32, 0xai32, COLOR_ELEMENT_CONSTRUCT)
    );
    let zero = 0.0f32.to_bits();
    for offset in [0xb4u32, 0xc0] {
        typed_call!(
            leaf::FAMILY,
            0x0041_6870,
            leaf::point3_new(e, base + offset, zero, zero, zero)
        );
    }
    for offset in [0x20u32, 0x24, 0x2c, 0x28, 0x30, 0x34, 0x38] {
        e.mem.set_u32(base + offset, 0);
    }
    pointer_set(e, base + 4, 0);
    pointer_set(e, base + 8, 0);
    let hour = float_from(e, INITIAL_GAME_HOUR);
    e.mem.set_u32(base + 0xec, hour);
    e.mem.set_u32(base + 0xf8, 4);
    for offset in [0xcu32, 0x1c, 0x18, 0x14, 0x10] {
        e.mem.set_u32(base + offset, 0);
    }
    e.mem.set_f32(base + 0xf0, 0.0);
    for offset in [0x11cu32, 0x124, 0x120, 0x128] {
        e.mem.set_u32(base + offset, 0);
    }
    for color in 0..10u32 {
        for word in 0..3 {
            let value = e.mem.u32(INITIAL_COLOR + 4 * word);
            e.mem.set_u32(base + 0x3c + 0xc * color + 4 * word, value);
        }
    }
    for word in 0..3 {
        let value = e.mem.u32(INITIAL_COLOR + 4 * word);
        e.mem.set_u32(base + 0xc0 + 4 * word, value);
    }
    e.mem.set_f32(base + 0xcc, 0.0);
    e.mem.set_f32(base + 0xd0, 1.0);
    e.mem.set_f32(base + 0xf4, 1.0);
    e.mem.set_f32(base + 0x110, 0.0);
    let block = typed_call!(crt::FAMILY, 0x0040_1000, crt::crt_a::operator_new(e, 8u32)).addr();
    let list = if block != 0 {
        e.call(LIST_CONSTRUCT, &args![block]).u32()
    } else {
        0
    };
    e.mem.set_u32(base + 0xfc, list);
    e.mem.set_f32(base + 0x100, 0.0);
    e.mem.set_u32(base + 0x108, 0);
    let setting = typed_call!(
        game_update::FAMILY,
        0x0040_3e20,
        game_update::readers::setting_float(e, SUN_GLARE_SETTING)
    );
    let value = float_from(e, setting);
    e.mem.set_u32(base + 0x10c, value);
    e.mem.set_u32(base + 0x118, 0);
    typed_call!(FAMILY, 0x0063_a030, sky_set_flag_0x20(e, base, true));
    let noon = float_from(e, INITIAL_HIGH_NOON);
    e.mem.set_u32(base + 0x12c, noon);
    let value = float_from(e, INITIAL_FLOAT_130);
    e.mem.set_u32(base + 0x130, value);
    e.mem.set_f32(base + 0x134, 0.0);
    this
}

// Typed from 0063a030
/// Sets flag 0x20 of `uiFlags` (`+0x118`) when the byte is not 0, else clears it.
pub fn sky_set_flag_0x20(_e: &mut Engine, sky: u32, on: bool) {
    let flags = _e.mem.u32(sky + 0x118);
    let flags = if on {
        flags | 0x20
    } else {
        flags & 0xffff_ffdf
    };
    _e.mem.set_u32(sky + 0x118, flags);
}

// Typed from 00639ce0
/// The low 31 bits of the word at `+0x18`.
pub fn low_bits_18(e: &mut Engine, this: Ptr) -> u32 {
    e.mem.u32(this.addr().wrapping_add(0x18)) & 0x7fff_ffff
}

// Typed from 00639d00
/// Keeps the top bit of the word at `+0x18` and puts the low 31 bits of `value` under it
/// (the word written twice, as the exe does).
pub fn set_low_bits_18(e: &mut Engine, this: Ptr, value: u32) {
    let slot = this.addr().wrapping_add(0x18);
    let top = e.mem.u32(slot) & 0x8000_0000;
    e.mem.set_u32(slot, top);
    let word = (value & 0x7fff_ffff) | e.mem.u32(slot);
    e.mem.set_u32(slot, word);
}

pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0063_9ce0, low_bits_18(Ptr) -> u32),
        entry!(0x0063_9d00, set_low_bits_18(Ptr, u32)),
        entry!(0x0063_9d40, sky_construct(Ptr) -> Ptr),
        entry!(0x0063_a030, sky_set_flag_0x20(u32, bool)),
    ]
}
