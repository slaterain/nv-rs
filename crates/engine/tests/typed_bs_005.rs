//! Differential fixtures adapted from the corresponding engine-bs unit tests.
use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::Diff;
use engine_typed::bs_audio::BSAudio;
mod bsgamesound_cases {
    use super::*;
    use engine_typed::bs_audio::{bsgamesound, BS_AUDIO};
    const AUDIO_INSTANCE: u32 = 0x011f_6d98;
    const AUDIO_MANAGER_INSTANCE: u32 = 0x00ad_9060;
    const DEFAULT_MAX_DISTANCE: u32 = 0x0102_23ec;
    const DEFAULT_MIN_DISTANCE: u32 = 0x0101_b268;
    const DEFAULT_DISTANCE_TO_LISTENER: u32 = 0x0101_6970;
    const ZERO: u32 = 0x0101_2060;
    const MINUS_ONE: u32 = 0x0101_a6b0;
    const SHORTEST_WINDOW: u32 = 0x0103_4200;
    const BS_RANDOM_CONSTRUCT: u32 = 0x00aa_5140;
    const BS_RANDOM_UNSIGNED_INT: u32 = 0x00aa_5230;
    const BS_GAME_SOUND_DESTRUCTOR: u32 = 0x00ae_93f0;
    const HEAP_FREE: u32 = 0x00aa_4060;
    const PRIORITY: u32 = 0x188;
    use bsgamesound::BSGameSound;
    mod tests {
        use super::*;
        use std::cell::RefCell;
        use std::rc::Rc;
        fn audio_engine(e: &mut Engine, with_callback: bool) {
            e.map(0x011f_6000, 0x1000);
            let audio = e.mem.alloc(0x38);
            e.put_vtable(0x0090_0000, &[0, 0, 0, 0, 0, 0, 0x0090_1000, 0]);
            e.mem.set_u32(audio, 0x0090_0000);
            e.register(0x0090_1000, |_, _| Ret::default());
            if with_callback {
                e.mem.set_u32(audio + 0x28, 0x0090_2000);
                e.register(0x0090_2000, |e, a| {
                    let end = a[0] + e.mem.cstr(a[0]).len() as u32;
                    e.mem.set_cstr(end, b"x.wav");
                    Ret::default()
                });
            }
            e.set_global(AUDIO_INSTANCE, audio);
        }
        fn window_engine(e: &mut Engine) {
            for page in [0x0101_2000, 0x0101_a000, 0x0103_4000] {
                e.map(page, 0x1000);
            }
            e.set_global(ZERO, 0.0f64);
            e.set_global(MINUS_ONE, -1.0f64);
            e.set_global(SHORTEST_WINDOW, 0.09375f64);
        }
        type Log = Rc<RefCell<Vec<(u32, Vec<u32>)>>>;

        #[test]
        fn bs_game_sound_set_filename_matches() {
            Diff::new(entry!(
                0x00ae_9460,
                bsgamesound::bs_game_sound_set_filename(Ptr<BSGameSound>, Ptr, u8) -> bool
            ))
            .family(&BS_AUDIO)
            .setup(|e, _| {
                audio_engine(e, false);
                let sound = e.new_object::<BSGameSound>();
                let name = e.mem.alloc(16);
                e.mem.set_cstr(name, b"a\\b.wav");

                args![sound, name, 0u32].to_vec()
            })
            .run()
            .assert_same();
        }

        #[test]
        fn fn_00ae95e0_matches() {
            Diff::new(entry!(
                0x00ae_95e0,
                bsgamesound::fn_00ae95e0(Ptr<BSGameSound>)
            ))
            .family(&BS_AUDIO)
            .setup(|e, _| {
                for page in [0x0101_6000, 0x0101_b000, 0x0102_2000] {
                    e.map(page, 0x1000);
                }
                e.set_global(DEFAULT_MAX_DISTANCE, 1500.0f32);
                e.set_global(DEFAULT_MIN_DISTANCE, 50.0f32);
                e.set_global(DEFAULT_DISTANCE_TO_LISTENER, f32::MAX);
                let sound = e.new_object::<BSGameSound>();
                e.mem.write(sound.addr(), &[0xffu8; 0x198]);
                args![sound].to_vec()
            })
            .run()
            .assert_same();
        }

        #[test]
        fn bs_game_sound_copy_matches() {
            Diff::new(entry!(
                0x00ae_97a0,
                bsgamesound::bs_game_sound_copy(Ptr<BSGameSound>, Ptr<BSGameSound>, u32)
            ))
            .family(&BS_AUDIO)
            .setup(|e, _| {
                audio_engine(e, false);
                let manager = e.mem.alloc(0x200);
                e.mem.set_u32(manager + 0x180, 41);
                e.register_double(AUDIO_MANAGER_INSTANCE, move |_, _| Ret {
                    eax: manager,
                    ..Ret::default()
                });
                let source = e.new_object::<BSGameSound>();
                e.mem.set_cstr(source.addr() + 0x36, b"s.wav");
                e.set(source, BSGameSound::iSoundHash, 5);
                e.set(source, BSGameSound::iDirectoryHash, 6);
                e.set(source, BSGameSound::iStateFlags, 0x20);
                e.set(source, BSGameSound::iFaderAttenuation, 9);
                e.set(source, BSGameSound::fEndTime, 0x7f80_0001);
                e.set(source, BSGameSound::pSoundPlayContext, 0x1234);
                let sound = e.new_object::<BSGameSound>();
                args![sound, source, 0u32].to_vec()
            })
            .run()
            .assert_same();
        }

        #[test]
        fn fn_00ae9af0_matches() {
            Diff::new(entry!(
                0x00ae_9af0,
                bsgamesound::fn_00ae9af0(Ptr<BSGameSound>)
            ))
            .family(&BS_AUDIO)
            .setup(|e, _| {
                let log: Log = Rc::new(RefCell::new(vec![]));
                let l = log.clone();
                e.register_double(0x0090_3000, move |_, a| {
                    l.borrow_mut().push((0x0090_3000, a.to_vec()));
                    Ret::default()
                });
                let sound = e.new_object::<BSGameSound>();
                e.set(sound, BSGameSound::fnPlayedCallback, 0x0090_3000);
                e.set(sound, BSGameSound::pSoundPlayContext, 0x77);
                e.set(sound, BSGameSound::iDurationInMS, 500);
                args![sound].to_vec()
            })
            .run()
            .assert_same();
        }

        #[test]
        fn fn_00ae9b50_matches() {
            Diff::new(entry!(
                0x00ae_9b50,
                bsgamesound::fn_00ae9b50(Ptr<BSGameSound>, u32, f32) -> bool
            ))
            .family(&BS_AUDIO)
            .inputs(&[
                engine_core::typed::diff::Input::Of(&[0, 1, 2]),
                engine_core::typed::diff::Input::Of(&[0, 1, 2]),
                engine_core::typed::diff::Input::F32,
            ])
            .setup(|e, c| {
                window_engine(e);
                let sound = e.new_object::<BSGameSound>();
                let (begin, end) = [(0f32, 0f32), (6., 18.), (18., 6.)][c.word(0) as usize];
                e.set(sound, BSGameSound::iWeatherFlags, 2);
                e.set(sound, BSGameSound::fBeginTime, begin.to_bits());
                e.set(sound, BSGameSound::fEndTime, end.to_bits());
                vec![sound.addr(), c.word(1), c.f32(2).to_bits()]
            })
            .run()
            .assert_same();
        }

        #[test]
        fn fn_00ae9c50_matches() {
            Diff::new(entry!(
                0x00ae_9c50,
                bsgamesound::fn_00ae9c50(Ptr<BSGameSound>, u8) -> u8
            ))
            .family(&BS_AUDIO)
            .setup(|e, _| {
                let sound = e.new_object::<BSGameSound>();
                e.set(sound, BSGameSound::iStateFlags, 0x1000);
                args![sound, 1u32].to_vec()
            })
            .run()
            .assert_same();
        }

        #[test]
        fn fn_00ae9cf0_matches() {
            Diff::new(entry!(
                0x00ae_9cf0,
                bsgamesound::fn_00ae9cf0(Ptr<BSGameSound>) -> u32
            ))
            .family(&BS_AUDIO)
            .setup(|e, _| {
                let sound = e.new_object::<BSGameSound>();
                e.set(sound, BSGameSound::iSoundTypeFlags, 0x2);
                args![sound].to_vec()
            })
            .run()
            .assert_same();
        }

        #[test]
        fn fn_00ae9d10_matches() {
            Diff::new(entry!(
                0x00ae_9d10,
                bsgamesound::fn_00ae9d10(Ptr<BSGameSound>) -> bool
            ))
            .family(&BS_AUDIO)
            .setup(|e, _| {
                let sound = e.new_object::<BSGameSound>();
                e.set(sound, BSGameSound::iSoundTypeFlags, 0x2);

                args![sound].to_vec()
            })
            .run()
            .assert_same();
        }

        #[test]
        fn bs_game_sound_calculate_hashes_matches() {
            Diff::new(entry!(
                0x00ae_9d50,
                bsgamesound::bs_game_sound_calculate_hashes(Ptr<BSGameSound>, u8) -> bool
            ))
            .family(&BS_AUDIO)
            .setup(|e, _| {
                audio_engine(e, false);
                let sound = e.new_object::<BSGameSound>();
                e.mem.set_cstr(sound.addr() + 0x36, b"ab");
                args![sound, 0u32].to_vec()
            })
            .run()
            .assert_same();
        }

        #[test]
        fn bs_game_sound_get_name_hash_matches() {
            Diff::new(entry!(0x00ae_9d80,bsgamesound::bs_game_sound_get_name_hash(Ptr) -> u32))
                .family(&BS_AUDIO)
                .setup(|_e, _| args![0u32].to_vec())
                .run()
                .assert_same();
        }

        #[test]
        fn bs_game_sound_prepare_matches() {
            Diff::new(entry!(
                0x00ae_9de0,
                bsgamesound::bs_game_sound_prepare(Ptr<BSGameSound>) -> bool
            ))
            .family(&BS_AUDIO)
            .setup(|e, _| {
                e.map(0x011c_4000, 0x1000);
                e.register(BS_RANDOM_CONSTRUCT, |_, _| Ret::default());
                e.register(BS_RANDOM_UNSIGNED_INT, |_, a| Ret {
                    eax: a[1] / 2,
                    ..Ret::default()
                });
                e.register(0x0090_4000, |_, _| Ret::default());
                let mut slots = vec![0u32; 28];
                slots[0x6c / 4] = 0x0090_4000;
                e.put_vtable(0x0090_5000, &slots);
                let sound = e.new_object::<BSGameSound>();
                e.mem.set_u32(sound.addr(), 0x0090_5000);
                e.set(sound, BSGameSound::iModifierFlags, 0x2);
                e.set(sound, BSGameSound::iDurationInMS, 1000);

                args![sound].to_vec()
            })
            .run()
            .assert_same();
        }

        #[test]
        fn bs_game_sound_is_playing_matches() {
            Diff::new(entry!(
                0x00ae_9ef0,
                bsgamesound::bs_game_sound_is_playing(Ptr<BSGameSound>) -> u32
            ))
            .family(&BS_AUDIO)
            .setup(|e, _| {
                let sound = e.new_object::<BSGameSound>();
                e.set(sound, BSGameSound::iStateFlags, 0x20);
                args![sound].to_vec()
            })
            .run()
            .assert_same();
        }

        #[test]
        fn bs_game_sound_is_in_decay_matches() {
            Diff::new(entry!(
                0x00ae_9f10,
                bsgamesound::bs_game_sound_is_in_decay(Ptr<BSGameSound>) -> u32
            ))
            .family(&BS_AUDIO)
            .setup(|e, _| {
                let sound = e.new_object::<BSGameSound>();
                e.set(sound, BSGameSound::iStateFlags, 0x20);

                args![sound].to_vec()
            })
            .run()
            .assert_same();
        }

        #[test]
        fn bs_game_sound_is_paused_matches() {
            Diff::new(entry!(
                0x00ae_9f30,
                bsgamesound::bs_game_sound_is_paused(Ptr<BSGameSound>) -> u32
            ))
            .family(&BS_AUDIO)
            .setup(|e, _| {
                let sound = e.new_object::<BSGameSound>();
                e.set(sound, BSGameSound::iStateFlags, 0x20);

                args![sound].to_vec()
            })
            .run()
            .assert_same();
        }

        #[test]
        fn bs_game_sound_get_volume_matches() {
            Diff::new(entry!(
                0x00ae_9f50,
                bsgamesound::bs_game_sound_get_volume(Ptr<BSGameSound>) -> f64
            ))
            .family(&BS_AUDIO)
            .setup(|e, _| {
                let sound = e.new_object::<BSGameSound>();
                e.set(sound, BSGameSound::iStateFlags, 0x20);

                e.set(sound, BSGameSound::iStateFlags, 0x8_0040);

                e.set(sound, BSGameSound::fCurrentVolume, 0.25f32.to_bits());
                args![sound].to_vec()
            })
            .run()
            .assert_same();
        }

        #[test]
        fn bs_game_sound_set_environment_type_matches() {
            Diff::new(entry!(
                0x00ae_9fb0,
                bsgamesound::bs_game_sound_set_environment_type(Ptr<BSGameSound>, u32)
            ))
            .family(&BS_AUDIO)
            .setup(|e, _| {
                let sound = e.new_object::<BSGameSound>();
                e.set(sound, BSGameSound::iStateFlags, 0x20);

                e.set(sound, BSGameSound::iStateFlags, 0x8_0040);

                e.set(sound, BSGameSound::fCurrentVolume, 0.25f32.to_bits());

                args![sound, 3u32].to_vec()
            })
            .run()
            .assert_same();
        }
    }
    mod n082_tests {
        use super::*;

        #[test]
        fn bs_game_sound_scalar_deleting_destructor_matches() {
            Diff::new(entry!(
                0x00ae_9ec0,
                bsgamesound::bs_game_sound_scalar_deleting_destructor(
                    Ptr<BSGameSound>,
                    u32,
                )
                    -> Ptr<BSGameSound>
            ))
            .setup(|e, _| {
                e.register(BS_GAME_SOUND_DESTRUCTOR, |_, _| Ret::default());
                e.register(HEAP_FREE, |_, _| Ret::default());
                let sound = 0x5000u32;

                args![sound, 0xfeu32].to_vec()
            })
            .run()
            .assert_same();
        }

        #[test]
        fn bs_game_sound_set_inaudible_matches() {
            Diff::new(entry!(
                0x00ae_9f70,
                bsgamesound::bs_game_sound_set_inaudible(Ptr<BSGameSound>, u8)
            ))
            .family(&BS_AUDIO)
            .setup(|e, _| {
                let sound = e.new_object::<BSGameSound>();
                e.set(sound, BSGameSound::iStateFlags, 0x101);
                args![sound, 0x101u32].to_vec()
            })
            .run()
            .assert_same();
        }

        #[test]
        fn bs_game_sound_priority_test_matches() {
            Diff::new(entry!(
                0x00ae_9fd0,
                bsgamesound::bs_game_sound_priority_test(Ptr<BSGameSound>, Ptr<BSGameSound>) -> u32
            ))
            .family(&BS_AUDIO)
            .setup(|e, _| {
                let a = e.new_object::<BSGameSound>();
                let b = e.new_object::<BSGameSound>();
                e.mem.set_u32(a.addr() + PRIORITY, 3);
                e.mem.set_u32(b.addr() + PRIORITY, 0xffff_fff0);
                args![a, b].to_vec()
            })
            .run()
            .assert_same();
        }

        #[test]
        fn bs_game_sound_priority_test_ov2_matches() {
            Diff::new(entry!(
                0x00ae_a000,
                bsgamesound::bs_game_sound_priority_test_ov2(Ptr<BSGameSound>, u32) -> u32
            ))
            .family(&BS_AUDIO)
            .setup(|e, _| {
                let a = e.new_object::<BSGameSound>();
                let b = e.new_object::<BSGameSound>();
                e.mem.set_u32(a.addr() + PRIORITY, 3);
                e.mem.set_u32(b.addr() + PRIORITY, 0xffff_fff0);

                args![a, 4u32].to_vec()
            })
            .run()
            .assert_same();
        }
    }
}
mod bsxenonaudio_cases {
    use super::*;
    use engine_typed::bs_audio::{bsxenonaudio, BS_AUDIO};
    const ERROR: u32 = 0x0040_fbe0;
    const MSG_CREATE: u32 = 0x010a_3b10;
    mod tests {
        use super::*;

        #[test]
        fn fn_00aea590_matches() {
            Diff::new(entry!(0x00ae_a590,bsxenonaudio::fn_00aea590(Ptr, i32, u32) -> bool))
                .family(&BS_AUDIO)
                .setup(|e, _| {
                    e.register(ERROR, |_, _| Ret::default());

                    args![0x100u32, 0u32, MSG_CREATE].to_vec()
                })
                .run()
                .assert_same();
        }

        #[test]
        fn fn_00aea730_matches() {
            Diff::new(entry!(0x00ae_a730,bsxenonaudio::fn_00aea730(Ptr, u32) -> Ptr))
                .family(&BS_AUDIO)
                .setup(|e, _| {
                    let this = e.mem.alloc(100);
                    e.mem.write(this, &[0xcd; 100]);
                    args![this, 0x4444u32].to_vec()
                })
                .run()
                .assert_same();
        }
    }
}
mod bsxenonaudiolistener_cases {
    use super::*;
    use engine_typed::bs_audio::{bsxenonaudiolistener, BS_AUDIO};
    const HEAP_FREE: u32 = 0x00aa_4060;
    mod tests {
        use super::*;

        #[test]
        fn bs_audio_listener_set_environment_type_matches() {
            Diff::new(entry!(
                0x00ae_ab50,
                bsxenonaudiolistener::bs_audio_listener_set_environment_type(Ptr, u32)
            ))
            .family(&BS_AUDIO)
            .setup(|e, _| {
                let listener = e.mem.alloc(0x7c);
                args![listener, 6u32].to_vec()
            })
            .run()
            .assert_same();
        }

        #[test]
        fn fn_00aeab70_matches() {
            Diff::new(entry!(0x00ae_ab70,bsxenonaudiolistener::fn_00aeab70(Ptr) -> u32))
                .family(&BS_AUDIO)
                .setup(|e, _| {
                    let listener = e.mem.alloc(0x7c);
                    e.call(0x00ae_ab50, &args![listener, 6u32]);

                    e.mem.set_u32(listener + 0x44, 9);
                    args![listener].to_vec()
                })
                .run()
                .assert_same();
        }
    }
    mod n082_tests {
        use super::*;

        #[test]
        fn bs_audio_listener_get_position_matches() {
            Diff::new(entry!(0x00ae_aad0,bsxenonaudiolistener::bs_audio_listener_get_position(Ptr) -> Ptr)).family(&BS_AUDIO).setup(|_e,_|{


args![0x5000u32].to_vec()
}).run().assert_same();
        }

        #[test]
        fn bs_audio_listener_get_front_orientation_matches() {
            Diff::new(entry!(0x00ae_aaf0,bsxenonaudiolistener::bs_audio_listener_get_front_orientation(Ptr) -> Ptr)).family(&BS_AUDIO).setup(|_e,_|{

args![0x5000u32].to_vec()
}).run().assert_same();
        }

        #[test]
        fn fn_00aeab10_matches() {
            Diff::new(entry!(0x00ae_ab10,bsxenonaudiolistener::fn_00aeab10(Ptr) -> Ptr))
                .family(&BS_AUDIO)
                .setup(|_e, _| args![0x5000u32].to_vec())
                .run()
                .assert_same();
        }

        #[test]
        fn bs_audio_listener_set_gain_matches() {
            Diff::new(entry!(
                0x00ae_ab30,
                bsxenonaudiolistener::bs_audio_listener_set_gain(Ptr, f32)
            ))
            .family(&BS_AUDIO)
            .setup(|e, _| {
                let listener = e.mem.alloc(0x48);
                args![listener, 0.75f32].to_vec()
            })
            .run()
            .assert_same();
        }

        #[test]
        fn bs_audio_listener_set_rolloff_factor_matches() {
            Diff::new(entry!(
                0x00ae_ab90,
                bsxenonaudiolistener::bs_audio_listener_set_rolloff_factor(Ptr, f32)
            ))
            .family(&BS_AUDIO)
            .setup(|e, _| {
                let listener = e.mem.alloc(0x48);
                args![listener, 2.5f32].to_vec()
            })
            .run()
            .assert_same();
        }

        #[test]
        fn bs_audio_listener_scalar_deleting_destructor_matches() {
            Diff::new(entry!(0x00ae_abb0,bsxenonaudiolistener::bs_audio_listener_scalar_deleting_destructor(Ptr, u32) -> Ptr)).family(&BS_AUDIO).setup(|e,_|{


        e.register(HEAP_FREE, |_, _| Ret::default());
        let listener = e.mem.alloc(0x48);
        e.mem.set_u32(listener, 0x1234);
        e.mem.set_u32(listener + 0x44, 7);

args![listener, 2u32].to_vec()
}).run().assert_same();
        }
    }
}
mod audio_defaults_cases {
    use super::*;
    use engine_typed::bs_audio::{audio_defaults, BS_AUDIO};
    const BS_AUDIO_DESTRUCTOR: u32 = 0x00ad_7000;
    const HEAP_FREE: u32 = 0x00aa_4060;
    mod tests {
        use super::*;

        #[test]
        fn fn_00ad87c0_matches() {
            Diff::new(entry!(0x00ad_87c0,audio_defaults::fn_00ad87c0(Ptr) -> u32))
                .family(&BS_AUDIO)
                .setup(|_e, _| args![0x5000u32].to_vec())
                .run()
                .assert_same();
        }
    }
    mod n082_tests {
        use super::*;

        #[test]
        fn fn_00ad8790_matches() {
            Diff::new(entry!(0x00ad_8790,audio_defaults::fn_00ad8790(Ptr, u32) -> Ptr))
                .family(&BS_AUDIO)
                .setup(|e, _| {
                    e.register(BS_AUDIO_DESTRUCTOR, |_, _| Ret::default());
                    e.register(HEAP_FREE, |_, _| Ret::default());
                    let _calls_to = |e: &Engine, addr: u32| -> Vec<Vec<u32>> {
                        e.call_log
                            .as_ref()
                            .unwrap()
                            .iter()
                            .filter(|c| c.0 == addr)
                            .map(|c| c.1.clone())
                            .collect()
                    };

                    args![0x5000u32, 0u32].to_vec()
                })
                .run()
                .assert_same();
        }
    }
}
mod audio_maps_cases {
    use super::*;
    use engine_typed::bs_audio::{audio_maps, BS_AUDIO};
    const INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;
    const BS_GAME_SOUND_RESET: u32 = 0x00ae_95e0;
    const QUEUED_MESSAGES_REMOVE_ALL: u32 = 0x00ae_8370;
    use engine_core::types::NiTPointerMap;
    mod tests {
        use super::*;

        #[test]
        fn fn_00ae91f0_matches() {
            Diff::new(entry!(
                0x00ae_91f0,
                audio_maps::fn_00ae91f0(Ptr<NiTPointerMap>)
            ))
            .family(&BS_AUDIO)
            .setup(|e, _| {
                e.register(0x0091_0010, |_, _| Ret::default());
                e.register(0x0091_0018, |_, _| Ret::default());
                e.put_vtable(0x0091_1000, &[0, 0, 0, 0, 0x0091_0010, 0, 0x0091_0018]);
                let map = e.new_object::<NiTPointerMap>();
                e.mem.set_u32(map.addr(), 0x0091_1000);
                let table = e.mem.alloc(12);
                let a = e.mem.alloc(12);
                let b = e.mem.alloc(12);
                let c = e.mem.alloc(12);
                e.mem.set_u32(a, b);
                e.mem.set_u32(table, a);
                e.mem.set_u32(table + 8, c);
                e.set(map, NiTPointerMap::m_uiHashSize, 3);
                e.set(map, NiTPointerMap::m_ppkHashTable, table);
                e.set(map, NiTPointerMap::m_uiCount, 3);

                args![map].to_vec()
            })
            .run()
            .assert_same();
        }

        #[test]
        fn fn_00ae9290_matches() {
            Diff::new(entry!(0x00ae_9290, audio_maps::fn_00ae9290(Ptr)))
                .family(&BS_AUDIO)
                .setup(|e, _| {
                    // The import slot is filled from the exe's import table at run
                    // time; here a double decrements.
                    e.register(INTERLOCKED_DECREMENT, |e, a| {
                        let v = e.mem.u32(a[0]).wrapping_sub(1);
                        e.mem.set_u32(a[0], v);
                        Ret {
                            eax: v,
                            ..Ret::default()
                        }
                    });
                    e.register(0x0091_2004, |_, _| Ret::default());
                    e.put_vtable(0x0091_3000, &[0, 0x0091_2004]);
                    let object = e.mem.alloc(8);
                    e.mem.set_u32(object, 0x0091_3000);
                    e.mem.set_u32(object + 4, 2);
                    let slot = e.mem.alloc(4);
                    e.mem.set_u32(slot, object);

                    args![slot].to_vec()
                })
                .run()
                .assert_same();
        }

        #[test]
        fn fn_00ae9360_matches() {
            Diff::new(entry!(0x00ae_9360,audio_maps::fn_00ae9360(Ptr) -> Ptr))
                .setup(|e, _| {
                    e.register(BS_GAME_SOUND_RESET, |_, _| Ret::default());
                    e.register(QUEUED_MESSAGES_REMOVE_ALL, |_, _| Ret::default());
                    let sound = e.mem.alloc(0x198);
                    e.mem.write(sound + 0x18c, &[0xffu8; 12]);

                    args![sound].to_vec()
                })
                .run()
                .assert_same();
        }

        #[test]
        fn fn_00ae93f0_matches() {
            Diff::new(entry!(0x00ae_93f0, audio_maps::fn_00ae93f0(Ptr)))
                .setup(|e, _| {
                    e.register(BS_GAME_SOUND_RESET, |_, _| Ret::default());
                    e.register(QUEUED_MESSAGES_REMOVE_ALL, |_, _| Ret::default());
                    let sound = e.mem.alloc(0x198);
                    e.mem.write(sound + 0x18c, &[0xffu8; 12]);

                    e.mem.set_u32(sound, 0);
                    args![sound].to_vec()
                })
                .run()
                .assert_same();
        }
    }
    mod n082_tests {
        use super::*;

        #[test]
        fn fn_00ae92d0_matches() {
            Diff::new(entry!(0x00ae_92d0,audio_maps::fn_00ae92d0(Ptr, u32) -> Ptr))
                .setup(|e, _| {
                    e.register(BS_GAME_SOUND_RESET, |_, _| Ret::default());
                    let sound = e.mem.alloc(0x198);
                    e.mem.write(sound + 0x18c, &[0xffu8; 12]);

                    args![sound, 0x77u32].to_vec()
                })
                .run()
                .assert_same();
        }
    }
}
mod win_audio_cases {
    use super::*;
    use engine_typed::bs_audio::{win_audio, BS_AUDIO};
    const GET_TICK_COUNT: u32 = 0x00fd_f060;
    const ATEXIT: u32 = 0x00ec_658f;
    const AUDIO_BASE_CONSTRUCTOR: u32 = 0x00ad_6f40;
    const MEMSET: u32 = 0x00ec_61c0;
    const FSEEK: u32 = 0x00ec_b65a;
    mod tests {
        use super::*;

        #[test]
        fn fn_00aea210_matches() {
            Diff::new(entry!(0x00ae_a210, win_audio::fn_00aea210(Ptr)))
                .family(&BS_AUDIO)
                .setup(|e, _| {
                    let this = e.mem.alloc(8);
                    e.mem.write(this, &[0xcd; 8]);
                    // The double copies the vtable word it finds when it runs to `+4`.
                    e.register(0x00ad_7000, |e, a| {
                        let seen = e.mem.u32(a[0]);
                        e.mem.set_u32(a[0] + 4, seen);
                        Ret::default()
                    });

                    args![Ptr::<()>::new(this)].to_vec()
                })
                .run()
                .assert_same();
        }
    }
    mod b049_tests {
        use super::*;

        #[test]
        fn fn_00aea020_matches() {
            Diff::new(entry!(0x00ae_a020, win_audio::fn_00aea020()))
                .family(&BS_AUDIO)
                .setup(|e, _| {
                    e.map(0x011f_6000, 0x2000);
                    e.register(AUDIO_BASE_CONSTRUCTOR, |_, _| Ret::default());
                    e.register(MEMSET, |_, _| Ret::default());
                    e.register(ATEXIT, |_, _| Ret::default());

                    args![].to_vec()
                })
                .run()
                .assert_same();
        }

        #[test]
        fn fn_00aea100_matches() {
            Diff::new(entry!(0x00ae_a100, win_audio::fn_00aea100(Ptr)))
                .family(&BS_AUDIO)
                .setup(|e, _| {
                    e.register(GET_TICK_COUNT, |_, _| 1500u32.into_ret());
                    let timer = e.mem.alloc(12);
                    e.mem.set_u32(timer, 100);
                    e.mem.set_u32(timer + 4, 1000);
                    args![timer].to_vec()
                })
                .run()
                .assert_same();
        }

        #[test]
        fn fn_00aea1b0_matches() {
            Diff::new(entry!(0x00ae_a1b0,win_audio::fn_00aea1b0(Ptr) -> Ptr))
                .family(&BS_AUDIO)
                .setup(|e, _| {
                    e.register(AUDIO_BASE_CONSTRUCTOR, |_, _| Ret::default());
                    e.register(MEMSET, |_, _| Ret::default());
                    let this = e.mem.alloc(0xa4);
                    e.mem.write(this, &[0xcd; 0xa4]);

                    args![this].to_vec()
                })
                .run()
                .assert_same();
        }
    }
    mod n082_tests {
        use super::*;

        #[test]
        fn fn_00aea180_matches() {
            Diff::new(entry!(0x00ae_a180,win_audio::fn_00aea180(Ptr, u32, u32, u32) -> i32))
                .family(&BS_AUDIO)
                .setup(|e, _| {
                    e.register(FSEEK, |_, _| 5u32.into_ret());

                    args![0u32, 1u32, 2u32, 0u32].to_vec()
                })
                .run()
                .assert_same();
        }
    }
}
mod audio_shutdown_cases {
    use super::*;
    use engine_typed::bs_audio::{audio_shutdown, BS_AUDIO};
    const AUDIO_SHUTDOWN: u32 = 0x00ad_7150;
    const IMPORT_CO_UNINITIALIZE: u32 = 0x00fd_f464;
    mod tests {
        use super::*;
        const LISTENER_DELETE: u32 = 0x0e10_0000;
        const RELEASE_3C: u32 = 0x0e10_0010;
        const RELEASE_38: u32 = 0x0e10_0020;

        #[test]
        fn fn_00aea4d0_matches() {
            Diff::new(entry!(
                0x00ae_a4d0,
                audio_shutdown::fn_00aea4d0(Ptr<BSAudio>)
            ))
            .family(&BS_AUDIO)
            .setup(|e, _| {
                for callee in [
                    AUDIO_SHUTDOWN,
                    IMPORT_CO_UNINITIALIZE,
                    LISTENER_DELETE,
                    RELEASE_3C,
                    RELEASE_38,
                ] {
                    e.register(callee, |_, _| Ret::default());
                }
                let this = Ptr::<BSAudio>::new(e.mem.alloc(0x40));
                e.set(this, BSAudio::bInitialized, 1);
                let mut objects = vec![];
                for (offset, slot, target) in [
                    (0x10u32, 0u32, LISTENER_DELETE),
                    (0x3c, 8, RELEASE_3C),
                    (0x38, 8, RELEASE_38),
                ] {
                    let vtable = e.mem.alloc(0x10);
                    e.mem.set_u32(vtable + slot, target);
                    let object = e.mem.alloc(8);
                    e.mem.set_u32(object, vtable);
                    e.mem.set_u32(this.addr() + offset, object);
                    objects.push(object);
                }

                args![this].to_vec()
            })
            .run()
            .assert_same();
        }
    }
}
mod audio_buffers_cases {
    use super::*;
    use engine_typed::bs_audio::{audio_buffers, BS_AUDIO};
    const ALLOCATE: u32 = 0x00aa_3e40;
    const GAME_SOUND_CONSTRUCT: u32 = 0x00ae_ac20;
    const SOUND_FOLDER: u32 = 0x0107_ce20;
    const WIN32_AUDIO_DESTRUCTOR: u32 = 0x00ae_a210;
    const HEAP_FREE: u32 = 0x00aa_4060;
    mod tests {
        use super::*;

        #[test]
        fn fn_00aea5c0_matches() {
            Diff::new(entry!(0x00ae_a5c0,audio_buffers::fn_00aea5c0(Ptr, u32) -> Ptr))
                .family(&BS_AUDIO)
                .setup(|e, _| {
                    e.register(ALLOCATE, |_, a| Ret {
                        eax: if a[1] == 0x230 { 0x0092_0000 } else { 1 },
                        ..Ret::default()
                    });
                    e.register(GAME_SOUND_CONSTRUCT, |_, a| Ret {
                        eax: a[0],
                        ..Ret::default()
                    });

                    args![0u32, 7u32].to_vec()
                })
                .run()
                .assert_same();
        }

        #[test]
        fn fn_00aea640_matches() {
            Diff::new(entry!(0x00ae_a640, audio_buffers::fn_00aea640(Ptr, Ptr)))
                .family(&BS_AUDIO)
                .setup(|e, _| {
                    e.map(0x0107_c000, 0x1000);
                    e.mem.set_cstr(SOUND_FOLDER, b"data\\sound\\");
                    let path = e.mem.alloc(0x104);
                    for (input, _output) in [
                        (&b"fx\\a.wav"[..], &b"data\\sound\\fx\\a.wav"[..]),
                        (b"song\\b.mp3", b"data\\sound\\song\\b.mp3"),
                        (b"sonx", b"sonx"),
                        (b"voice", b"voice"),
                    ] {
                        e.mem.set_cstr(path, input);
                        e.call(0x00ae_a640, &args![0u32, path]);
                    }

                    args![0u32, 0u32].to_vec()
                })
                .run()
                .assert_same();
        }
    }
    mod n082_tests {
        use super::*;

        #[test]
        fn fn_00aea700_matches() {
            Diff::new(entry!(0x00ae_a700,audio_buffers::fn_00aea700(Ptr, u32) -> Ptr))
                .setup(|e, _| {
                    e.register(WIN32_AUDIO_DESTRUCTOR, |_, _| Ret::default());
                    e.register(HEAP_FREE, |_, _| Ret::default());
                    let _calls_to = |e: &Engine, addr: u32| -> Vec<Vec<u32>> {
                        e.call_log
                            .as_ref()
                            .unwrap()
                            .iter()
                            .filter(|c| c.0 == addr)
                            .map(|c| c.1.clone())
                            .collect()
                    };

                    args![0x5000u32, 2u32].to_vec()
                })
                .run()
                .assert_same();
        }
    }
}
mod win_listener_cases {
    use super::*;
    use engine_typed::bs_audio::{win_listener, BS_AUDIO};
    const WIN32_LISTENER_VTABLE: u32 = 0x010a_3b7c;
    mod b049_tests {
        use super::*;

        #[test]
        fn fn_00aea890_matches() {
            Diff::new(entry!(0x00ae_a890,win_listener::fn_00aea890(Ptr) -> u32))
                .family(&BS_AUDIO)
                .setup(|_e, _| args![0x1000u32].to_vec())
                .run()
                .assert_same();
        }

        #[test]
        fn fn_00aea990_matches() {
            Diff::new(entry!(
                0x00ae_a990,
                win_listener::fn_00aea990(Ptr, Ptr, Ptr)
            ))
            .family(&BS_AUDIO)
            .setup(|e, _| {
                let this = e.mem.alloc(0x64);
                let front = e.mem.alloc(12);
                let up = e.mem.alloc(12);
                for i in 0..3 {
                    e.mem.set_u32(front + 4 * i, 10 + i);
                    e.mem.set_u32(up + 4 * i, 20 + i);
                }
                args![this, front, up].to_vec()
            })
            .run()
            .assert_same();
        }
    }
    mod n082_tests {
        use super::*;

        #[test]
        fn fn_00aea800_matches() {
            Diff::new(entry!(0x00ae_a800, win_listener::fn_00aea800(Ptr)))
                .family(&BS_AUDIO)
                .setup(|_e, _| args![0u32].to_vec())
                .run()
                .assert_same();
        }

        #[test]
        fn fn_00aeaa10_matches() {
            Diff::new(entry!(0x00ae_aa10, win_listener::fn_00aeaa10(Ptr, Ptr)))
                .family(&BS_AUDIO)
                .setup(|e, _| {
                    let slots: Vec<u32> = (0..0x20).map(|i| 0x8000 + 4 * i).collect();
                    e.put_vtable(0x7000, &slots);
                    e.register(0x8040, |_, _| Ret::default());
                    let sound = e.mem.alloc(4);
                    e.mem.set_u32(sound, 0x7000);
                    let this = e.mem.alloc(0x64);
                    let velocity = e.mem.alloc(12);
                    e.mem.set_f32(velocity, 1.0);
                    e.mem.set_f32(velocity + 4, -2.0);
                    e.mem.set_u32(velocity + 8, 0x7f80_0001);
                    // Without a sound listener only the copy (as words, the NaN untouched).

                    args![this, velocity].to_vec()
                })
                .run()
                .assert_same();
        }

        #[test]
        fn fn_00aeaab0_matches() {
            Diff::new(entry!(0x00ae_aab0, win_listener::fn_00aeaab0(Ptr)))
                .family(&BS_AUDIO)
                .setup(|e, _| {
                    let this = e.mem.alloc(0x64);
                    e.mem.set_u32(this, WIN32_LISTENER_VTABLE);
                    e.mem.set_u32(this + 0x44, 5);
                    e.mem.set_u32(this + 0x48, 9);
                    args![this].to_vec()
                })
                .run()
                .assert_same();
        }
    }
}
mod lifecycle {
    use super::*;
    use bsgamesound::BSGameSound;
    use engine_core::typed::diff::{Case, Input};
    use engine_typed::bs_audio::{bsgamesound, bsxenonaudio, win_audio, win_listener, BS_AUDIO};
    fn listener(e: &mut Engine) -> u32 {
        let slots: Vec<u32> = (0..0x20).map(|i| 0x8000 + 4 * i).collect();
        e.put_vtable(0x7000, &slots);
        for slot in [8, 0x34, 0x38, 0x3c, 0x44] {
            e.register(0x8000 + slot, |_, _| Ret::default());
        }
        let sound = e.mem.alloc(4);
        e.mem.set_u32(sound, 0x7000);
        let this = e.mem.alloc(0x64);
        e.mem.set_u32(this + 0x48, sound);
        e.map(0x010a_3000, 0x1000);
        e.set_global(0x010a_3be8, 0.5f64);
        this
    }
    fn timer(e: &mut Engine, _: &Case) -> Vec<u32> {
        e.register(0x00fd_f060, |_, _| 1234u32.into_ret());
        let t = e.mem.alloc(12);
        e.mem.set_u32(t + 8, 7);
        vec![t]
    }

    #[test]
    fn reset_timers() {
        Diff::new(entry!(0x00ae_a0a0,win_audio::fn_00aea0a0(Ptr)-> Ptr))
            .family(&BS_AUDIO)
            .setup(timer)
            .run()
            .assert_same();
        Diff::new(entry!(0x00ae_a0d0, win_audio::fn_00aea0d0(Ptr)))
            .family(&BS_AUDIO)
            .setup(timer)
            .run()
            .assert_same();
        Diff::new(entry!(0x00ae_a150, win_audio::fn_00aea150(Ptr)))
            .family(&BS_AUDIO)
            .setup(timer)
            .run()
            .assert_same();
    }
    #[test]
    fn listener_state() {
        Diff::new(entry!(0x00ae_a770, win_listener::fn_00aea770(Ptr)))
            .family(&BS_AUDIO)
            .setup(|e, _| vec![listener(e)])
            .run()
            .assert_same();
        Diff::new(entry!(0x00ae_a8b0, win_listener::fn_00aea8b0(Ptr)))
            .family(&BS_AUDIO)
            .setup(|e, _| vec![listener(e)])
            .run()
            .assert_same();
    }
    #[test]
    fn listener_position() {
        Diff::new(entry!(0x00ae_a810, win_listener::fn_00aea810(Ptr, Ptr)))
            .family(&BS_AUDIO)
            .setup(|e, _| {
                let p = listener(e);
                for a in [0x00fd_f334, 0x0043_9ef0, 0x0045_7990] {
                    e.register_double(a, |_, _| Ret::default());
                }
                vec![p, e.mem.alloc(12)]
            })
            .run()
            .assert_same();
    }
    #[test]
    fn listener_factor() {
        Diff::new(entry!(0x00ae_a9d0, win_listener::fn_00aea9d0(Ptr, f32)))
            .family(&BS_AUDIO)
            .setup(|e, _| vec![listener(e), 0.75f32.to_bits()])
            .run()
            .assert_same();
    }
    #[test]
    fn listener_delete() {
        Diff::new(entry!(0x00ae_aa80,win_listener::fn_00aeaa80(Ptr, u32)-> Ptr))
            .family(&BS_AUDIO)
            .inputs(&[Input::Flag])
            .setup(|e, c| {
                e.register_double(0x00aa_4060, |_, _| Ret::default());
                vec![listener(e), c.word(0)]
            })
            .run()
            .assert_same();
    }
    #[test]
    fn sound_update() {
        Diff::new(entry!(
            0x00ae_9960,
            bsgamesound::bs_game_sound_update(Ptr<BSGameSound>, u32) -> bool
        ))
        .family(&BS_AUDIO)
        .inputs(&[Input::Flag])
        .setup(|e, c| {
            let p = e.new_object::<BSGameSound>();
            e.set(p, BSGameSound::iSoundTypeFlags, 0x100 | (2 * c.word(0)));
            vec![p.addr(), 0]
        })
        .run()
        .assert_same();
    }
    #[test]
    fn audio_init() {
        Diff::new(entry!(
            0x00ae_a230,
            bsxenonaudio::bs_xenon_audio_init(Ptr<BSAudio>, u32)
        ))
        .family(&BS_AUDIO)
        .inputs(&[Input::Flag])
        .setup(|e, c| {
            let p = e.mem.alloc(0xa4);
            e.mem.set_u8(p + 5, c.word(0).to_le_bytes()[0]);
            e.map(0x011f_6da0, 4);
            for a in [0x00ad_9060, 0x00ad_9640, 0x00ad_7020] {
                e.register_double(a, |_, _| Ret::default());
            }
            vec![p, 7]
        })
        .run()
        .assert_same();
    }
}
