use engine_core::prelude::*;
const BLEND_UPDATE_WORLD_DATA: u32 = 0x00c8_17d0;
const ROTATION_EQUAL: u32 = 0x004d_9ae0;
const ROTATION_SOURCE: u32 = 0x011a_9448;
const TRANSLATION_DIFFERS: u32 = 0x0043_9090;
const TRANSLATION_SOURCE: u32 = 0x011f_426c;
fn copy_words(e: &mut Engine, from: u32, to: u32, words: u32) {
    for word in 0..words {
        let value = e.mem.u32(from + 4 * word);
        e.mem.set_u32(to + 4 * word, value);
    }
}
// Typed from 00c88450
pub fn weapon_object_update_world_data(e: &mut Engine, this: u32, update: u32) {
    let node = e.mem.u32(this + 8);
    if node != 0 {
        let differs = e
            .call(TRANSLATION_DIFFERS, &args![node + 0x58, TRANSLATION_SOURCE])
            .bool();
        if differs
            || !e
                .call(ROTATION_EQUAL, &args![node + 0x34, ROTATION_SOURCE])
                .bool()
        {
            copy_words(e, ROTATION_SOURCE, node + 0x34, 9);
            copy_words(e, TRANSLATION_SOURCE, node + 0x58, 3);
        }
    }
    e.call(BLEND_UPDATE_WORLD_DATA, &args![this, update]);
}
