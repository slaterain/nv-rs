use engine_core::prelude::*;
const TRACK_FIRST_SECTOR: u32 = 0x00da_4430;
// Typed from 00da6fa0
pub fn the_track_is_cleared_and_given_its_first_sector(
    e: &mut Engine,
    _a0: u32,
    _a1: u32,
    track: u32,
) -> u32 {
    if track != 0 {
        e.mem.set_u32(track, 0);
        e.mem.set_u32(track + 4, 0);
        e.mem.set_u32(track + 8, 0x8000_0000);
    }
    e.call(TRACK_FIRST_SECTOR, &args![track]);
    track.wrapping_add(0x10)
}
