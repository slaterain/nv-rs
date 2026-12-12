use super::layouts::HkpLinearParametricCurve;
use engine_core::prelude::*;
const CURVE_VTABLE: u32 = 0x010e_80b4;
const JUST_PAST: u32 = 0x0101_3ea4;
const ONE: u32 = 0x0101_2068;
const ZERO: u32 = 0x0101_1d78;
fn store(e: &mut Engine, addr: u32, v: Lanes) {
    for (lane, value) in v.iter().enumerate() {
        e.mem.set_f32(
            addr.wrapping_add(4 * u32::try_from(lane).expect("index fits in a game word")),
            *value,
        );
    }
}
type Lanes = [f32; 4];
// Typed from 00e48030
pub fn the_constructor_sets_the_defaults(
    e: &mut Engine,
    this: Ptr<HkpLinearParametricCurve>,
) -> Ptr<HkpLinearParametricCurve> {
    let zero: f32 = e.global(ZERO);
    let smoothing: f32 = e.global(JUST_PAST);
    let one: f32 = e.global(ONE);
    let base = this.addr();
    e.mem.set_f32(base + 8, x87_quiet(smoothing));
    e.mem.set_u32(base, CURVE_VTABLE);
    e.mem.set_u16(base + 6, 1);
    e.mem.set_u8(base + 0xc, 0);
    e.mem.set_u32(base + 0x20, 0);
    e.mem.set_u32(base + 0x24, 0);
    e.mem.set_u32(base + 0x28, 0x8000_0000);
    e.mem.set_u32(base + 0x2c, 0);
    e.mem.set_u32(base + 0x30, 0);
    e.mem.set_u32(base + 0x34, 0x8000_0000);
    store(e, base + 0x10, [zero, one, zero, zero]);
    this
}
