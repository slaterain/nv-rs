//! Bethesda audio handles and their manager calls on game and audio threads.
//! Manager and listener calculations preserve single-precision stores and use
//! x87 truncation for integer outputs.
//! Handle calls forward floating-point words. ITR and audio shutdown replacements
//! use address dispatch and clear the direct flag while installed.
use engine_core::typed::{Family, FamilyId, Threads};

pub mod audio_buffers;
pub mod audio_defaults;
pub mod audio_maps;
pub mod audio_shutdown;
pub mod bsaudiomanager;
pub mod bsgamesound;
pub mod bsxenonaudio;
pub mod bsxenonaudiolistener;
pub mod handle;
pub mod win_audio;
pub mod win_listener;
pub const FAMILY: FamilyId = FamilyId::new(59);
pub static BS_AUDIO: Family = Family {
    name: "bs_audio",
    id: FAMILY,
    past_gate: true,
    threads: Threads::Both,
    stage2: false,
    funcs,
};
fn funcs() -> Vec<(u32, engine_core::prelude::AbiFn)> {
    let mut functions = handle::funcs();
    functions.extend(bsgamesound::registrations());
    functions.extend(bsxenonaudio::registrations());
    functions.extend(bsxenonaudiolistener::registrations());
    functions.extend(audio_defaults::registrations());
    functions.extend(audio_maps::registrations());
    functions.extend(win_audio::registrations());
    functions.extend(audio_shutdown::registrations());
    functions.extend(audio_buffers::registrations());
    functions.extend(win_listener::registrations());
    functions.extend(bsaudiomanager::registrations());
    functions
}
crate::image! {
 pub struct BSAudio / AudioImage: 0x38 {
 0 vtable:u32,4 bAudioEnabled:u8,5 bInitialized:u8,6 reserved:[u8;10],
 0x10 pListener:engine_core::Ptr = u32,0x14 tail:[u8;36],
 }
}
