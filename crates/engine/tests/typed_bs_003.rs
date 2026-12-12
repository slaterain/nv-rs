//! Differential fixtures adapted from the corresponding engine-bs unit tests.
use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::Diff;
use engine_typed::bs_audio::handle::Handle as BSSoundHandle;
mod bsaudiomanager_cases {
    use super::*;
    use engine_typed::bs_audio::{bsaudiomanager, BS_AUDIO};
    const FREE_TABLE: u32 = 0x00aa_10f0;
    const DEFAULT_MESSAGE_VECTOR: u32 = 0x011f_426c;
    const MILLISECOND_SCALE: u32 = 0x0101_7b70;
    const NOT_TES_SOUND_TEXT: u32 = 0x010a_3478;
    const HUGE_DISTANCE_LIMIT: u32 = 0x010a_3470;
    const HUGE_DISTANCE_REPLACEMENT: u32 = 0x0101_2054;
    const IMPORT_ENTER_CRITICAL_SECTION: u32 = 0x00fd_f05c;
    const IMPORT_LEAVE_CRITICAL_SECTION: u32 = 0x00fd_f100;
    const IMPORT_INITIALIZE_CRITICAL_SECTION: u32 = 0x00fd_f054;
    const IMPORT_DELETE_CRITICAL_SECTION: u32 = 0x00fd_f058;
    const IMPORT_GET_TICK_COUNT: u32 = 0x00fd_f060;
    const IMPORT_INTERLOCKED_INCREMENT: u32 = 0x00fd_f1c0;
    const IMPORT_INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;
    const IMPORT_WAIT_FOR_SINGLE_OBJECT: u32 = 0x00fd_f1c8;
    const VECTOR_DESTRUCTOR_ITERATOR: u32 = 0x00ec_5fce;
    const MESSAGE_STACK_DESTRUCTOR: u32 = 0x00ae_7550;
    const MESSAGE_CONSTRUCTOR: u32 = 0x00ae_8650;
    const MESSAGE_DESTRUCTOR: u32 = 0x00ae_86d0;
    const DEBUG_SOUND_INFO_CONSTRUCTOR: u32 = 0x00ae_8770;
    const DEBUG_SOUND_INFO_DESTRUCTOR: u32 = 0x00ae_8830;
    const DEBUG_SOUND_INFO_ASSIGN: u32 = 0x00ae_88c0;
    const MAP_CLEAR: u32 = 0x00ae_91f0;
    const LIST_CLEAR: u32 = 0x00ae_8370;
    const SMART_POINTER_ASSIGN: u32 = 0x006e_5cc0;
    const SMART_POINTER_SET: u32 = 0x0066_b0d0;
    const SOUND_ID: u32 = 0x04;
    const SOUND_FILENAME: u32 = 0x36;
    const CACHE_ENABLED_SETTING: u32 = CACHE_FLUSH_FLAG;
    const AUDIO_CACHE_SIZE_SETTING: u32 = 0x011f_6ecc;
    const MAX_CACHED_SOUND_SIZE_SETTING: u32 = 0x011f_6ed8;
    const DIALOGUE_FADE_DECIBELS: u32 = 0x011f_6e84;
    const DIALOGUE_FADE_SECONDS_IN: u32 = 0x011f_6e90;
    const DIALOGUE_FADE_SECONDS_OUT: u32 = 0x011f_6e9c;
    const TIME_MULTIPLIER: u32 = 0x011a_c3a0;
    const RANGE_MARGIN: u32 = 0x0108_2d20;
    const FREQUENCY_TOLERANCE: u32 = 0x0101_6408;
    const EMITTER_HEIGHT_OFFSET: u32 = 0x0101_79e0;
    const FADE_MESSAGE_X: u32 = 0x010a_3484;
    const PERCENT_SCALE: u32 = 0x0101_7a40;
    const TWO_DOUBLE: u32 = 0x0101_1590;
    const TWO_POWER_32_DOUBLE: u32 = 0x0101_a6b8;
    const FADE_ATTENUATION_SCALE: u32 = 0x0108_8f48;
    const TIME_CONSTRAINT_SCALE: u32 = 0x0103_4200;
    const DEBUG_PRINT: u32 = 0x005b_5e40;
    const LIST_REMOVE_AT: u32 = 0x00ae_8090;
    const LIST_NEW_NODE: u32 = 0x0043_a010;
    const LIST_ADD_NODE_TAIL: u32 = 0x00a1_1db0;
    const LIST_NODE_FREE: u32 = 0x0045_cee0;
    const LOAD_TASK_BASE_CONSTRUCTOR: u32 = 0x00c3_ce60;
    const LOAD_TASK_BASE_DESTRUCTOR: u32 = 0x00c3_cea0;
    const LOAD_TASK_SET_FILE_NAME: u32 = 0x00c3_cee0;
    const LOAD_TASK_SET_CONTEXT: u32 = 0x00c3_cf60;
    const LOAD_TASK_DESCRIBE: u32 = 0x00c3_d0e0;
    const FILE_NAME_FIX: u32 = 0x00af_4310;
    const THREAD_BASE_CONSTRUCTOR: u32 = 0x00aa_6360;
    const THREAD_BASE_DESTRUCTOR: u32 = 0x00aa_63c0;
    const THREAD_STOP_STEP: u32 = 0x00aa_6590;
    const STRCPY: u32 = 0x00ec_6370;
    const IMPORT_GET_CURRENT_THREAD_ID: u32 = 0x00fd_f1d0;
    const IMPORT_TRY_ENTER_CRITICAL_SECTION: u32 = 0x00fd_f1b0;
    const IMPORT_SLEEP: u32 = 0x00fd_f104;
    const IMPORT_CREATE_SEMAPHORE: u32 = 0x00fd_f0b4;
    const IMPORT_RELEASE_SEMAPHORE: u32 = 0x00fd_f1b4;
    const IMPORT_CLOSE_HANDLE: u32 = 0x00fd_f07c;
    const SOUND_STATE_FLAGS: u32 = 0x10;
    const SOUND_CURRENT_VOLUME: u32 = 0x24;
    use bsaudiomanager::AudioLoadTask;
    use bsaudiomanager::AudioMessageStack;
    use bsaudiomanager::BSAudioManager;
    use bsaudiomanager::BSAudioManagerThread;
    use bsaudiomanager::BSDebugSoundInfo;
    use bsaudiomanager::BSSoundInfo;
    use bsaudiomanager::BSSoundMessage;
    use engine_core::types::BSSimpleList;
    use engine_core::types::NiTPointerList;
    const CACHE_FLUSH_FLAG: u32 = 0x011f_6ec0;
    mod tests {
        use super::*;
        use std::cell::RefCell;
        use std::rc::Rc;
        fn ret(value: u32) -> Ret {
            Ret {
                eax: value,
                ..Ret::default()
            }
        }
        fn engine(e: &mut Engine) {
            let imports = [
                (IMPORT_ENTER_CRITICAL_SECTION, "EnterCriticalSection"),
                (IMPORT_LEAVE_CRITICAL_SECTION, "LeaveCriticalSection"),
                (
                    IMPORT_INITIALIZE_CRITICAL_SECTION,
                    "InitializeCriticalSection",
                ),
                (IMPORT_DELETE_CRITICAL_SECTION, "DeleteCriticalSection"),
                (IMPORT_GET_TICK_COUNT, "GetTickCount"),
                (IMPORT_INTERLOCKED_INCREMENT, "InterlockedIncrement"),
                (IMPORT_INTERLOCKED_DECREMENT, "InterlockedDecrement"),
            ]
            .map(|(slot, name)| engine_core::exe::Import {
                slot,
                dll: "KERNEL32.dll".into(),
                name: name.into(),
            });
            assert_eq!(e.register_imports(&imports), 7);
            for page in [
                0x0101_2000,
                0x0101_7000,
                0x010a_3000,
                0x011f_4000,
                0x011f_5000,
                0x011f_6000,
                0x011f_7000,
            ] {
                e.map(page, 0x1000);
            }
            e.mem.set_f64(MILLISECOND_SCALE, 1000.0);
            e.mem
                .set_f64(HUGE_DISTANCE_LIMIT, 3.402_823_466_385_288_6e37);
            e.mem.set_f32(HUGE_DISTANCE_REPLACEMENT, -1.0);
            e.mem.set_cstr(NOT_TES_SOUND_TEXT, b"NotTESSound");
            for (i, v) in [1.0f32, 2.0, 3.0].into_iter().enumerate() {
                e.mem.set_f32(DEFAULT_MESSAGE_VECTOR + 4 * i as u32, v);
            }
        }
        fn list_push(e: &mut Engine, list: u32, element: u32) {
            let node = e.mem.alloc(12);
            e.mem.set_u32(node + 8, element);
            let tail = e.mem.u32(list + 4);
            e.mem.set_u32(node + 4, tail);
            if tail == 0 {
                e.mem.set_u32(list, node);
            } else {
                e.mem.set_u32(tail, node);
            }
            e.mem.set_u32(list + 4, node);
            let count = e.mem.u32(list + 8);
            e.mem.set_u32(list + 8, count + 1);
        }
        fn fake_pointer_assign(e: &mut Engine, a: &[u32]) -> Ret {
            let new = e.mem.u32(a[1]);
            let old = e.mem.u32(a[0]);
            if new != old {
                if old != 0 {
                    let count = e.mem.u32(old + 4);
                    e.mem.set_u32(old + 4, count - 1);
                }
                e.mem.set_u32(a[0], new);
                if new != 0 {
                    let count = e.mem.u32(new + 4);
                    e.mem.set_u32(new + 4, count + 1);
                }
            }
            ret(a[0])
        }
        struct FakeVtable {
            address: u32,
        }
        fn fake_vtable(e: &mut Engine, address: u32) -> FakeVtable {
            let log: VtableLog = Rc::new(RefCell::new(Vec::new()));
            let returns: VtableReturns = Rc::new(RefCell::new(Default::default()));
            let mut slots = Vec::new();
            let code = 0x7300_0000 + (address & 0xfff_ffff);
            for slot in (0..0x80).step_by(4) {
                let target = code + slot;
                slots.push(target);
                let log = log.clone();
                let returns = returns.clone();
                e.register_double(target, move |_, a| {
                    log.borrow_mut().push((slot, a[0], a[1..].to_vec()));
                    returns.borrow().get(&slot).copied().unwrap_or_default()
                });
            }
            e.put_vtable(address, &slots);
            FakeVtable { address }
        }
        fn engine2(e: &mut Engine) {
            engine(e);
            extend_engine(e);
        }
        fn fake_sound(e: &mut Engine, vtable: &FakeVtable, id: u32) -> u32 {
            let sound = e.mem.alloc(0x198);
            e.mem.set_u32(sound, vtable.address);
            e.mem.set_u32(sound + SOUND_ID, id);
            sound
        }
        fn fake_message(e: &mut Engine, words: [u32; 4], vector: [f32; 3]) -> Ptr<BSSoundMessage> {
            let message: Ptr<BSSoundMessage> = e.new_object();
            for (i, w) in words.into_iter().enumerate() {
                e.mem.set_u32(message.addr() + 4 * i as u32, w);
            }
            for (i, v) in vector.into_iter().enumerate() {
                e.mem.set_f32(message.addr() + 0x14 + 4 * i as u32, v);
            }
            message
        }
        fn fake_remove_at(e: &mut Engine, a: &[u32]) -> Ret {
            let node = e.mem.u32(a[1]);
            let next = e.mem.u32(node);
            let previous = e.mem.u32(node + 4);
            if previous == 0 {
                e.mem.set_u32(a[0], next);
            } else {
                e.mem.set_u32(previous, next);
            }
            if next == 0 {
                e.mem.set_u32(a[0] + 4, previous);
            } else {
                e.mem.set_u32(next + 4, previous);
            }
            e.mem.set_u32(a[1], next);
            let count = e.mem.u32(a[0] + 8);
            e.mem.set_u32(a[0] + 8, count - 1);
            ret(e.mem.u32(node + 8))
        }
        fn chain_node(e: &mut Engine, item: u32, next: u32) -> u32 {
            let node = e.mem.alloc(8);
            e.mem.set_u32(node, item);
            e.mem.set_u32(node + 4, next);
            node
        }
        fn install_word_compare(e: &mut Engine) -> u32 {
            e.register(0x7700_0000, |_, a| {
                ret((a[0] as i32).cmp(&(a[1] as i32)) as i32 as u32)
            });
            0x7700_0000
        }
        fn counted_object(e: &mut Engine, vtable: &FakeVtable, count: u32) -> u32 {
            let object = e.mem.alloc(8);
            e.mem.set_u32(object, vtable.address);
            e.mem.set_u32(object + 4, count);
            object
        }
        fn install_strcpy(e: &mut Engine) {
            e.register(STRCPY, |e, a| {
                let mut index = 0;
                loop {
                    let byte = e.mem.u8(a[1] + index);
                    e.mem.set_u8(a[0] + index, byte);
                    if byte == 0 {
                        break;
                    }
                    index += 1;
                }
                ret(a[0])
            });
        }
        type VtableLog = Rc<RefCell<Vec<(u32, u32, Vec<u32>)>>>;
        type VtableReturns = Rc<RefCell<std::collections::HashMap<u32, Ret>>>;

        fn extend_engine(e: &mut Engine) {
            let imports = [
                (IMPORT_TRY_ENTER_CRITICAL_SECTION, "TryEnterCriticalSection"),
                (IMPORT_GET_CURRENT_THREAD_ID, "GetCurrentThreadId"),
                (IMPORT_SLEEP, "Sleep"),
            ]
            .map(|(slot, name)| engine_core::exe::Import {
                slot,
                dll: "KERNEL32.dll".into(),
                name: name.into(),
            });
            assert_eq!(e.register_imports(&imports), 3);
            for page in [
                0x0101_1000,
                0x0101_3000,
                0x0101_6000,
                0x0101_a000,
                0x0102_9000,
                0x0103_4000,
                0x0106_3000,
                0x0108_2000,
                0x0108_8000,
                0x011a_c000,
                0x011c_4000,
                0x0120_2000,
            ] {
                e.map(page, 0x1000);
            }
            e.mem.set_f64(0x0102_90b0, 0.25);
            e.mem.set_f32(0x0101_622c, 0.25);
            e.mem.set_f32(TIME_MULTIPLIER, 1.0);
            e.mem.set_f64(RANGE_MARGIN, 1.05);
            e.mem.set_f64(FREQUENCY_TOLERANCE, 0.01);
            e.mem.set_f64(EMITTER_HEIGHT_OFFSET, 200.0);
            e.mem.set_f64(PERCENT_SCALE, 100.0);
            e.mem.set_f64(TWO_DOUBLE, 2.0);
            e.mem.set_f64(TWO_POWER_32_DOUBLE, 4_294_967_296.0);
            e.mem.set_f64(FADE_ATTENUATION_SCALE, 3500.0);
            e.mem.set_f64(TIME_CONSTRAINT_SCALE, 0.09375);
            e.mem.set_f32(FADE_MESSAGE_X, 38.0);
            e.mem.set_f32(DIALOGUE_FADE_DECIBELS, 6.0);
            e.mem.set_f32(DIALOGUE_FADE_SECONDS_IN, 2.0);
            e.mem.set_f32(DIALOGUE_FADE_SECONDS_OUT, 1.0);
            e.mem.set_u32(AUDIO_CACHE_SIZE_SETTING, 0x800);
            e.mem.set_u32(MAX_CACHED_SOUND_SIZE_SETTING, 0x100);
            e.mem.set_u8(CACHE_ENABLED_SETTING, 1);
        }

        #[test]
        fn fn_00ae5f70_matches() {
            Diff::new(entry!(
                0x00ae_5f70,
                bsaudiomanager::fn_00ae5f70(
                    Ptr<BSAudioManager>,
                    Ptr<BSSoundHandle>,
                    u32,
                    u32,
                    u32,
                    u32,
                    u32,
                    u32,
                ) -> Ptr<BSSoundHandle>
            ))
            .family(&BS_AUDIO)
            .setup(|e, _| {
                engine(e);
                let this: Ptr<BSAudioManager> = e.new_object();
                let result = e.mem.alloc(12);
                e.mem.write(result, &[7; 12]);
                args![this.addr(), result, 1, 2, 3, 4, 5, 6].to_vec()
            })
            .run()
            .assert_same();
        }

        #[test]
        fn fn_00ae5fb0_matches() {
            Diff::new(entry!(0x00ae_5fb0,bsaudiomanager::fn_00ae5fb0(u32, u32) -> i32))
                .family(&BS_AUDIO)
                .setup(|e, _| {
                    engine(e);
                    let this: Ptr<BSAudioManager> = e.new_object();
                    let result = e.mem.alloc(12);
                    e.mem.write(result, &[7; 12]);
                    let _returned = e
                        .call(0x00ae5f70, &[this.addr(), result, 1, 2, 3, 4, 5, 6])
                        .u32();

                    let first = e.mem.alloc(4);
                    let second = e.mem.alloc(4);
                    e.mem.set_u32(first, 3);
                    e.mem.set_u32(second, 5);
                    args![first, second].to_vec()
                })
                .run()
                .assert_same();
        }

        #[test]
        fn bs_audio_manager_set_audio_cache_size_in_k_matches() {
            Diff::new(entry!(
                0x00ae_6bf0,
                bsaudiomanager::bs_audio_manager_set_audio_cache_size_in_k(
                    Ptr<BSAudioManager>,
                    u32,
                )
            ))
            .family(&BS_AUDIO)
            .setup(|e, _| {
                engine2(e);
                let this: Ptr<BSAudioManager> = e.new_object();
                let logged = Rc::new(RefCell::new(Vec::new()));
                let log = logged.clone();
                e.register_double(DEBUG_PRINT, move |_, a| {
                    log.borrow_mut().push(a.to_vec());
                    ret(0)
                });
                args![this, 1024u32].to_vec()
            })
            .run()
            .assert_same();
        }

        #[test]
        fn fn_00ae6c60_matches() {
            Diff::new(entry!(
                0x00ae_6c60,
                bsaudiomanager::fn_00ae6c60(Ptr<BSAudioManager>) -> u32
            ))
            .family(&BS_AUDIO)
            .setup(|e, _| {
                engine2(e);
                let this: Ptr<BSAudioManager> = e.new_object();
                let logged = Rc::new(RefCell::new(Vec::new()));
                let log = logged.clone();
                e.register_double(DEBUG_PRINT, move |_, a| {
                    log.borrow_mut().push(a.to_vec());
                    ret(0)
                });
                e.call(0x00ae6bf0, &args![this, 1024u32]);
                args![this].to_vec()
            })
            .run()
            .assert_same();
        }

        #[test]
        fn fn_00ae6cf0_matches() {
            Diff::new(entry!(
                0x00ae_6cf0,
                bsaudiomanager::fn_00ae6cf0(Ptr<BSAudioManager>) -> u8
            ))
            .family(&BS_AUDIO)
            .setup(|e, _| {
                engine2(e);
                let this: Ptr<BSAudioManager> = e.new_object();
                let logged = Rc::new(RefCell::new(Vec::new()));
                let log = logged.clone();
                e.register_double(DEBUG_PRINT, move |_, a| {
                    log.borrow_mut().push(a.to_vec());
                    ret(0)
                });
                e.call(0x00ae6bf0, &args![this, 1024u32]);

                // Too large: logged and ignored.
                e.call(0x00ae6bf0, &args![this, 5000u32]);

                args![this].to_vec()
            })
            .run()
            .assert_same();
        }

        #[test]
        fn fn_00ae6ca0_matches() {
            Diff::new(entry!(
                0x00ae_6ca0,
                bsaudiomanager::fn_00ae6ca0(Ptr<BSAudioManager>, u8)
            ))
            .family(&BS_AUDIO)
            .setup(|e, _| {
                engine2(e);
                let this: Ptr<BSAudioManager> = e.new_object();
                let logged = Rc::new(RefCell::new(Vec::new()));
                let log = logged.clone();
                e.register_double(DEBUG_PRINT, move |_, a| {
                    log.borrow_mut().push(a.to_vec());
                    ret(0)
                });
                e.call(0x00ae6bf0, &args![this, 1024u32]);

                // Too large: logged and ignored.
                e.call(0x00ae6bf0, &args![this, 5000u32]);

                // Zero switches the cache off (and flushes it).

                e.call(0x00ae6bf0, &args![this, 0u32]);

                args![this, 1u8].to_vec()
            })
            .run()
            .assert_same();
        }

        #[test]
        fn fn_00ae6d30_matches() {
            Diff::new(entry!(
                0x00ae_6d30,
                bsaudiomanager::fn_00ae6d30(Ptr<BSAudioManager>, u32) -> bool
            ))
            .family(&BS_AUDIO)
            .setup(|e, _| {
                engine2(e);
                let this: Ptr<BSAudioManager> = e.new_object();
                let table = e.mem.alloc(16);
                e.set(this, BSAudioManager::pPauseEntries, table);
                e.set(this, BSAudioManager::iPauseListSize, 2);
                args![this, 0x6u32].to_vec()
            })
            .run()
            .assert_same();
        }

        #[test]
        fn fn_00ae6de0_matches() {
            Diff::new(entry!(
                0x00ae_6de0,
                bsaudiomanager::fn_00ae6de0(Ptr<BSAudioManager>, u32, u8) -> bool
            ))
            .family(&BS_AUDIO)
            .setup(|e, _| {
                engine2(e);
                let this: Ptr<BSAudioManager> = e.new_object();
                let table = e.mem.alloc(16);
                e.set(this, BSAudioManager::pPauseEntries, table);
                e.set(this, BSAudioManager::iPauseListSize, 2);

                args![this, 0x6u32, 0u8].to_vec()
            })
            .run()
            .assert_same();
        }

        #[test]
        fn fn_00ae6e60_matches() {
            Diff::new(entry!(
                0x00ae_6e60,
                bsaudiomanager::fn_00ae6e60(Ptr<BSAudioManager>, u32, u8) -> bool
            ))
            .family(&BS_AUDIO)
            .setup(|e, _| {
                engine2(e);
                let this: Ptr<BSAudioManager> = e.new_object();
                let table = e.mem.alloc(16);
                e.set(this, BSAudioManager::pPauseEntries, table);
                e.set(this, BSAudioManager::iPauseListSize, 2);

                // Any-bit mode and exact mode.

                // The table is full now.

                args![this, 0x6u32, 1u8].to_vec()
            })
            .run()
            .assert_same();
        }

        #[test]
        fn fn_00ae6f50_matches() {
            Diff::new(entry!(
                0x00ae_6f50,
                bsaudiomanager::fn_00ae6f50(Ptr<AudioLoadTask>, u32) -> Ptr<AudioLoadTask>
            ))
            .family(&BS_AUDIO)
            .setup(|e, _| {
                engine2(e);
                let task: Ptr<AudioLoadTask> = e.new_object();
                let sound = e.mem.alloc(0x198);
                e.mem.set_cstr(sound + SOUND_FILENAME, b"data\\x.wav");
                let calls = Rc::new(RefCell::new(Vec::new()));
                let log = calls.clone();
                e.register_double(LOAD_TASK_BASE_CONSTRUCTOR, move |_, a| {
                    log.borrow_mut().push(("base", a.to_vec()));
                    ret(a[0])
                });
                e.register(FILE_NAME_FIX, |e, a| {
                    let name = e.mem.cstr(a[0]);

                    e.mem.set_cstr(a[1], &name);
                    ret(0)
                });
                let log = calls.clone();
                e.register_double(LOAD_TASK_SET_FILE_NAME, move |e, a| {
                    let name = e.mem.cstr(a[1]);
                    log.borrow_mut()
                        .push(("name", vec![a[0], name.len() as u32]));
                    ret(0)
                });
                let log = calls.clone();
                e.register_double(LOAD_TASK_SET_CONTEXT, move |_, a| {
                    log.borrow_mut().push(("context", a.to_vec()));
                    ret(0)
                });
                args![task, sound].to_vec()
            })
            .run()
            .assert_same();
        }

        #[test]
        fn fn_00ae7020_matches() {
            Diff::new(entry!(
                0x00ae_7020,
                bsaudiomanager::fn_00ae7020(Ptr<AudioLoadTask>)
            ))
            .family(&BS_AUDIO)
            .setup(|e, _| {
                engine2(e);
                let task: Ptr<AudioLoadTask> = e.new_object();
                let ran = Rc::new(RefCell::new(Vec::new()));
                let log = ran.clone();
                e.register_double(LOAD_TASK_BASE_DESTRUCTOR, move |_, a| {
                    log.borrow_mut().push(a[0]);
                    ret(0)
                });
                args![task].to_vec()
            })
            .run()
            .assert_same();
        }

        #[test]
        fn audio_load_task_scalar_deleting_destructor_matches() {
            Diff::new(entry!(
                0x00ae_7b10,
                bsaudiomanager::audio_load_task_scalar_deleting_destructor(
                    Ptr<AudioLoadTask>,
                    u32,
                )
                    -> Ptr<AudioLoadTask>
            ))
            .family(&BS_AUDIO)
            .setup(|e, _| {
                engine2(e);
                let task: Ptr<AudioLoadTask> = e.new_object();
                let ran = Rc::new(RefCell::new(Vec::new()));
                let log = ran.clone();
                e.register_double(LOAD_TASK_BASE_DESTRUCTOR, move |_, a| {
                    log.borrow_mut().push(a[0]);
                    ret(0)
                });
                e.call(0x00ae7020, &args![task]);

                // The scalar deleting destructor frees the task when asked to.
                e.register(LOAD_TASK_BASE_DESTRUCTOR, |_, _| ret(0));
                let block = e.mem.alloc(0x38);
                args![block, 1].to_vec()
            })
            .run()
            .assert_same();
        }

        #[test]
        fn audio_load_task_get_description_matches() {
            Diff::new(entry!(
                0x00ae_7480,
                bsaudiomanager::audio_load_task_get_description(
                    Ptr<AudioLoadTask>,
                    u32,
                    u32,
                ) -> u32
            ))
            .family(&BS_AUDIO)
            .setup(|e, _| {
                engine2(e);
                let task: Ptr<AudioLoadTask> = e.new_object();
                e.register(LOAD_TASK_DESCRIBE, |_, _a| ret(7));
                args![task, 0x1000u32, 64u32].to_vec()
            })
            .run()
            .assert_same();
        }

        #[test]
        fn bs_audio_manager_thread_thread_proc_matches() {
            Diff::new(entry!(
                0x00ae_74b0,
                bsaudiomanager::bs_audio_manager_thread_thread_proc(
                    Ptr<BSAudioManagerThread>,
                ) -> u32
            ))
            .family(&BS_AUDIO)
            .expect_stops(|_| true)
            .setup(|e, _| {
                engine2(e);
                let thread: Ptr<BSAudioManagerThread> = e.new_object();
                e.mem.set_u32(thread.addr() + 0x34, 0xbeef);
                e.mem.set_u32(thread.addr() + 0x30, 1);
                e.mem.set_u8(thread.addr() + 0x48, 1);
                let waited = Rc::new(RefCell::new(Vec::new()));
                let log = waited.clone();
                e.register_double(IMPORT_WAIT_FOR_SINGLE_OBJECT, move |_, a| {
                    log.borrow_mut().push(a.to_vec());
                    ret(0)
                });
                let sleeps = Rc::new(RefCell::new(0));
                let count = sleeps.clone();
                e.register_double(IMPORT_SLEEP, move |_, _a| {
                    *count.borrow_mut() += 1;
                    if *count.borrow() == 3 {
                        panic!("stop the thread");
                    }
                    ret(0)
                });
                args![thread].to_vec()
            })
            .run()
            .assert_same();
        }

        #[test]
        fn bs_audio_manager_thread_constructor_matches() {
            Diff::new(entry!(
                0x00ae_77d0,
                bsaudiomanager::bs_audio_manager_thread_constructor(
                    Ptr<BSAudioManagerThread>,
                )
                    -> Ptr<BSAudioManagerThread>
            ))
            .family(&BS_AUDIO)
            .setup(|e, _| {
                engine2(e);
                let thread: Ptr<BSAudioManagerThread> = e.new_object();
                let made = Rc::new(RefCell::new(Vec::new()));
                let log = made.clone();
                e.register_double(IMPORT_CREATE_SEMAPHORE, move |_, a| {
                    log.borrow_mut().push(a.to_vec());
                    ret(0x1000 + log.borrow().len() as u32)
                });
                e.register(THREAD_BASE_CONSTRUCTOR, |_, a| ret(a[0]));
                args![thread].to_vec()
            })
            .run()
            .assert_same();
        }

        #[test]
        fn fn_00ae78a0_matches() {
            Diff::new(entry!(
                0x00ae_78a0,
                bsaudiomanager::fn_00ae78a0(Ptr<BSAudioManagerThread>)
            ))
            .family(&BS_AUDIO)
            .setup(|e, _| {
                engine2(e);
                let thread: Ptr<BSAudioManagerThread> = e.new_object();
                e.mem.set_u32(thread.addr() + 0x34, 0xa1);
                e.mem.set_u32(thread.addr() + 0x40, 0xa2);
                let closed = Rc::new(RefCell::new(Vec::new()));
                let log = closed.clone();
                e.register_double(IMPORT_CLOSE_HANDLE, move |_, a| {
                    log.borrow_mut().push(a[0]);
                    ret(1)
                });
                let base = Rc::new(RefCell::new(Vec::new()));
                let log = base.clone();
                e.register_double(THREAD_BASE_DESTRUCTOR, move |_, a| {
                    log.borrow_mut().push(a[0]);
                    ret(0)
                });
                args![thread].to_vec()
            })
            .run()
            .assert_same();
        }

        #[test]
        fn bs_audio_manager_thread_scalar_deleting_destructor_matches() {
            Diff::new(entry!(
                0x00ae_7870,
                bsaudiomanager::bs_audio_manager_thread_scalar_deleting_destructor(
                    Ptr<BSAudioManagerThread>,
                    u32,
                )
                    -> Ptr<
                    BSAudioManagerThread,
                >
            ))
            .family(&BS_AUDIO)
            .setup(|e, _| {
                engine2(e);
                let thread: Ptr<BSAudioManagerThread> = e.new_object();
                e.mem.set_u32(thread.addr() + 0x34, 0xa1);
                e.mem.set_u32(thread.addr() + 0x40, 0xa2);
                let closed = Rc::new(RefCell::new(Vec::new()));
                let log = closed.clone();
                e.register_double(IMPORT_CLOSE_HANDLE, move |_, a| {
                    log.borrow_mut().push(a[0]);
                    ret(1)
                });
                let base = Rc::new(RefCell::new(Vec::new()));
                let log = base.clone();
                e.register_double(THREAD_BASE_DESTRUCTOR, move |_, a| {
                    log.borrow_mut().push(a[0]);
                    ret(0)
                });
                e.call(0x00ae78a0, &args![thread]);

                let block = e.mem.alloc(0x4c);
                args![block, 1].to_vec()
            })
            .run()
            .assert_same();
        }

        #[test]
        fn fn_00ae7a50_matches() {
            Diff::new(entry!(
                0x00ae_7a50,
                bsaudiomanager::fn_00ae7a50(Ptr<BSAudioManagerThread>)
            ))
            .family(&BS_AUDIO)
            .setup(|e, _| {
                engine2(e);
                let thread: Ptr<BSAudioManagerThread> = e.new_object();
                e.mem.set_u32(thread.addr() + 0x40, 0xb2);
                e.mem.set_u32(thread.addr() + 0x34, 0xb1);
                e.mem.set_u32(thread.addr() + 0x30, 1);
                let released = Rc::new(RefCell::new(Vec::new()));
                let log = released.clone();
                e.register_double(IMPORT_RELEASE_SEMAPHORE, move |_, a| {
                    log.borrow_mut().push(a.to_vec());
                    ret(1)
                });
                e.register(IMPORT_WAIT_FOR_SINGLE_OBJECT, |_, _a| ret(0));
                args![thread].to_vec()
            })
            .run()
            .assert_same();
        }

        #[test]
        fn fn_00ae7ac0_matches() {
            Diff::new(entry!(
                0x00ae_7ac0,
                bsaudiomanager::fn_00ae7ac0(Ptr<BSAudioManagerThread>)
            ))
            .family(&BS_AUDIO)
            .setup(|e, _| {
                engine2(e);
                let thread: Ptr<BSAudioManagerThread> = e.new_object();
                e.mem.set_u32(thread.addr() + 0x40, 0xb2);
                e.mem.set_u32(thread.addr() + 0x34, 0xb1);
                e.mem.set_u32(thread.addr() + 0x30, 1);
                let released = Rc::new(RefCell::new(Vec::new()));
                let log = released.clone();
                e.register_double(IMPORT_RELEASE_SEMAPHORE, move |_, a| {
                    log.borrow_mut().push(a.to_vec());
                    ret(1)
                });
                e.register(IMPORT_WAIT_FOR_SINGLE_OBJECT, |_, _a| ret(0));
                e.call(0x00ae7a50, &args![thread]);

                // The second semaphore counted up, the first down, flag cleared.

                let stops = Rc::new(RefCell::new(Vec::new()));
                let log = stops.clone();
                e.register_double(THREAD_STOP_STEP, move |_, a| {
                    log.borrow_mut().push(a.to_vec());
                    ret(0)
                });
                args![thread].to_vec()
            })
            .run()
            .assert_same();
        }

        #[test]
        fn fn_00ae7510_matches() {
            Diff::new(entry!(
                0x00ae_7510,
                bsaudiomanager::fn_00ae7510(Ptr<AudioMessageStack>) -> Ptr<AudioMessageStack>
            ))
            .family(&BS_AUDIO)
            .setup(|e, _| {
                engine2(e);
                let stack: Ptr<AudioMessageStack> = e.new_object();
                e.mem.write(stack.addr(), &[0xaa; 16]);
                args![stack].to_vec()
            })
            .run()
            .assert_same();
        }

        #[test]
        fn audio_message_stack_push_matches() {
            Diff::new(entry!(
                0x00ae_75f0,
                bsaudiomanager::audio_message_stack_push(Ptr<AudioMessageStack>, u32)
            ))
            .setup(|e, _| {
                engine2(e);
                let stack: Ptr<AudioMessageStack> = e.new_object();
                e.mem.write(stack.addr(), &[0xaa; 16]);

                let deleted = Rc::new(RefCell::new(Vec::new()));
                let log = deleted.clone();
                e.register_double(MESSAGE_DESTRUCTOR, move |_, a| {
                    log.borrow_mut().push(a[0]);
                    ret(0)
                });
                e.register(MESSAGE_CONSTRUCTOR, |_, a| ret(a[0]));
                let first = e.mem.alloc(0x20);
                let _second = e.mem.alloc(0x20);
                args![stack, first].to_vec()
            })
            .run()
            .assert_same();
        }

        #[test]
        fn fn_00ae76b0_matches() {
            Diff::new(entry!(
                0x00ae_76b0,
                bsaudiomanager::fn_00ae76b0(Ptr<AudioMessageStack>) -> u32
            ))
            .setup(|e, _| {
                engine2(e);
                let stack: Ptr<AudioMessageStack> = e.new_object();
                e.call(0x00ae_7510, &args![stack]);
                let first = e.mem.alloc(0x20);
                let second = e.mem.alloc(0x20);
                e.call(0x00ae75f0, &args![stack, first]);
                e.call(0x00ae75f0, &args![stack, second]);
                e.call(0x00ae75f0, &args![stack, 0u32]);

                args![stack].to_vec()
            })
            .run()
            .assert_same();
        }

        #[test]
        fn fn_00ae7550_matches() {
            Diff::new(entry!(
                0x00ae_7550,
                bsaudiomanager::fn_00ae7550(Ptr<AudioMessageStack>)
            ))
            .setup(|e, _| {
                engine2(e);
                let stack: Ptr<AudioMessageStack> = e.new_object();
                e.set(stack, AudioMessageStack::bBottomless, true);
                e.register(MESSAGE_CONSTRUCTOR, |_, a| ret(a[0]));
                e.clock_ms = 4250;
                let _made = e.call(0x00ae76b0, &args![stack]).u32();

                // Not bottomless and empty: nothing.
                e.set(stack, AudioMessageStack::bBottomless, false);

                // The destructor pops every message, destroying and freeing it.
                let deleted = Rc::new(RefCell::new(Vec::new()));
                let log = deleted.clone();
                e.register_double(MESSAGE_DESTRUCTOR, move |_, a| {
                    log.borrow_mut().push(a[0]);
                    ret(0)
                });
                let first = e.mem.alloc(0x20);
                let second = e.mem.alloc(0x20);
                e.call(0x00ae75f0, &args![stack, first]);
                e.call(0x00ae75f0, &args![stack, second]);
                args![stack].to_vec()
            })
            .run()
            .assert_same();
        }

        #[test]
        fn bs_audio_manager_scalar_deleting_destructor_matches() {
            Diff::new(entry!(
                0x00ae_77a0,
                bsaudiomanager::bs_audio_manager_scalar_deleting_destructor(
                    Ptr<BSAudioManager>,
                    u32,
                )
                    -> Ptr<BSAudioManager>
            ))
            .setup(|e, _| {
                engine2(e);
                e.register(LIST_CLEAR, |_, _| ret(0));
                e.register(MAP_CLEAR, |_, _| ret(0));
                e.register(FREE_TABLE, |_, _| ret(0));
                e.register(MESSAGE_STACK_DESTRUCTOR, |_, _| ret(0));
                e.register(VECTOR_DESTRUCTOR_ITERATOR, |_, _| ret(0));
                let block = e.mem.alloc(0x188);

                args![block, 1].to_vec()
            })
            .run()
            .assert_same();
        }

        #[test]
        fn bs_sound_info_operator_assign_matches() {
            Diff::new(entry!(
                0x00ae_7920,
                bsaudiomanager::bs_sound_info_operator_assign(
                    Ptr<BSSoundInfo>,
                    Ptr<BSSoundInfo>,
                ) -> Ptr<BSSoundInfo>
            ))
            .setup(|e, _| {
                engine2(e);
                let debug_copies = Rc::new(RefCell::new(Vec::new()));
                let log = debug_copies.clone();
                e.register_double(DEBUG_SOUND_INFO_ASSIGN, move |_, a| {
                    log.borrow_mut().push(a.to_vec());
                    ret(a[0])
                });
                let source: Ptr<BSSoundInfo> = e.new_object();
                let target: Ptr<BSSoundInfo> = e.new_object();
                e.set(source, BSSoundInfo::iID, 5);
                e.set(source, BSSoundInfo::fFrequency, 1.5);
                e.set(source, BSSoundInfo::fVolume, 0.25);
                e.set(source, BSSoundInfo::uiSoundType, 0x44);
                e.set(source, BSSoundInfo::uiDuration, 900);
                e.set(source, BSSoundInfo::bIsPlaying, 1);
                args![target, source].to_vec()
            })
            .run()
            .assert_same();
        }

        #[test]
        fn fn_00ae7990_matches() {
            Diff::new(entry!(
                0x00ae_7990,
                bsaudiomanager::fn_00ae7990(
                    Ptr<BSSoundMessage>,
                    Ptr<BSSoundMessage>,
                ) -> Ptr<BSSoundMessage>
            ))
            .setup(|e, _| {
                engine2(e);
                let debug_copies = Rc::new(RefCell::new(Vec::new()));
                let log = debug_copies.clone();
                e.register_double(DEBUG_SOUND_INFO_ASSIGN, move |_, a| {
                    log.borrow_mut().push(a.to_vec());
                    ret(a[0])
                });
                let source: Ptr<BSSoundInfo> = e.new_object();
                let _target: Ptr<BSSoundInfo> = e.new_object();
                e.set(source, BSSoundInfo::iID, 5);
                e.set(source, BSSoundInfo::fFrequency, 1.5);
                e.set(source, BSSoundInfo::fVolume, 0.25);
                e.set(source, BSSoundInfo::uiSoundType, 0x44);
                e.set(source, BSSoundInfo::uiDuration, 900);
                e.set(source, BSSoundInfo::bIsPlaying, 1);

                // A message: the words, the smart pointer, the vector.
                e.register(SMART_POINTER_ASSIGN, fake_pointer_assign);
                let object = e.mem.alloc(8);
                e.mem.set_u32(object + 4, 1);
                let from = fake_message(e, [7, 8, 9, 10], [1.5, 2.5, 3.5]);
                e.mem.set_u32(from.addr() + 0x10, object);
                let to = fake_message(e, [0, 0, 0, 0], [0.0; 3]);
                args![to, from].to_vec()
            })
            .run()
            .assert_same();
        }

        #[test]
        fn fn_00ae8150_matches() {
            Diff::new(entry!(0x00ae_8150,bsaudiomanager::fn_00ae8150(u32, u32) -> u32))
                .family(&BS_AUDIO)
                .setup(|e, _| {
                    engine2(e);
                    e.register(LIST_REMOVE_AT, fake_remove_at);
                    let list = e.mem.alloc(12);
                    for element in [10u32, 20, 30] {
                        list_push(e, list, element);
                    }
                    let wanted = e.mem.alloc(4);
                    e.mem.set_u32(wanted, 20);
                    args![list, wanted].to_vec()
                })
                .run()
                .assert_same();
        }

        #[test]
        fn fn_00ae8370_matches() {
            Diff::new(entry!(
                0x00ae_8370,
                bsaudiomanager::fn_00ae8370(Ptr<NiTPointerList>)
            ))
            .family(&BS_AUDIO)
            .setup(|e, _| {
                engine2(e);
                let freed = Rc::new(RefCell::new(Vec::new()));
                let log = freed.clone();
                e.register_double(LIST_NODE_FREE, move |_e, a| {
                    log.borrow_mut().push(a.to_vec());
                    ret(0)
                });
                let list: Ptr<NiTPointerList> = e.new_object();
                list_push(e, list.addr(), 1);
                list_push(e, list.addr(), 2);
                let _nodes = {
                    let first = e.mem.u32(list.addr());
                    vec![first, e.mem.u32(first)]
                };
                args![list].to_vec()
            })
            .run()
            .assert_same();
        }

        #[test]
        fn fn_00ae83e0_matches() {
            Diff::new(entry!(
                0x00ae_83e0,
                bsaudiomanager::fn_00ae83e0(Ptr<BSSimpleList>)
            ))
            .family(&BS_AUDIO)
            .setup(|e, _| {
                engine2(e);
                let third = chain_node(e, 3, 0);
                let second = chain_node(e, 2, third);
                let head = chain_node(e, 1, second);
                args![head].to_vec()
            })
            .run()
            .assert_same();
        }

        #[test]
        fn fn_00ae8470_matches() {
            Diff::new(entry!(
                0x00ae_8470,
                bsaudiomanager::fn_00ae8470(Ptr<BSSimpleList>, u32)
            ))
            .family(&BS_AUDIO)
            .setup(|e, _| {
                engine2(e);
                let compare = install_word_compare(e);
                let mut next = 0;
                for item in [4u32, 1, 3, 2, 5].into_iter().rev() {
                    next = chain_node(e, item, next);
                }
                args![next, compare].to_vec()
            })
            .run()
            .assert_same();
        }

        #[test]
        fn fn_00ae8550_matches() {
            Diff::new(entry!(
                0x00ae_8550,
                bsaudiomanager::fn_00ae8550(Ptr<BSSimpleList>, u32, u32, u32)
            ))
            .family(&BS_AUDIO)
            .setup(|e, _| {
                engine2(e);
                let compare = install_word_compare(e);
                let mut next = 0;
                for item in [4u32, 1, 3, 2, 5].into_iter().rev() {
                    next = chain_node(e, item, next);
                }
                e.call(0x00ae8470, &[next, compare]);
                // One pass only: 00ae84d7 does not start the walk again.

                // The shell sort on an array of words (13 of them: two gaps).
                let words = [9u32, 3, 7, 1, 8, 2, 6, 0, 5, 4, 12, 11, 10];
                let array = e.mem.alloc(4 * words.len() as u32);
                for (i, w) in words.iter().enumerate() {
                    e.mem.set_u32(array + 4 * i as u32, *w);
                }
                args![0, array, compare, words.len() as u32].to_vec()
            })
            .run()
            .assert_same();
        }

        #[test]
        fn bs_simple_list_audio_debug_string_sort_matches() {
            Diff::new(entry!(
                0x00ae_81e0,
                bsaudiomanager::bs_simple_list_audio_debug_string_sort(Ptr<BSSimpleList>, u32)
            ))
            .family(&BS_AUDIO)
            .setup(|e, _| {
                engine2(e);
                let compare = install_word_compare(e);
                let mut next = 0;
                for item in [30u32, 10, 20].into_iter().rev() {
                    next = chain_node(e, item, next);
                }
                let _old_second = e.mem.u32(next + 4);
                args![next, compare].to_vec()
            })
            .run()
            .assert_same();
        }

        #[test]
        fn fn_00ae8650_matches() {
            Diff::new(entry!(
                0x00ae_8650,
                bsaudiomanager::fn_00ae8650(Ptr<BSSoundMessage>) -> Ptr<BSSoundMessage>
            ))
            .family(&BS_AUDIO)
            .setup(|e, _| {
                engine(e);
                let message: Ptr<BSSoundMessage> = e.new_object();
                for offset in (0..0x20).step_by(4) {
                    e.mem.set_u32(message.addr() + offset, 0xdead_beef);
                }
                args![message].to_vec()
            })
            .run()
            .assert_same();
        }

        #[test]
        fn bs_sound_message_destructor_matches() {
            Diff::new(entry!(
                0x00ae_86d0,
                bsaudiomanager::bs_sound_message_destructor(Ptr<BSSoundMessage>)
            ))
            .family(&BS_AUDIO)
            .setup(|e, _| {
                engine(e);
                let _vtable = fake_vtable(e, 0x7200_0000);
                let message: Ptr<BSSoundMessage> = e.new_object();
                // No pointer: nothing is called.

                args![message].to_vec()
            })
            .run()
            .assert_same();
        }

        #[test]
        fn bs_debug_sound_info_constructor_matches() {
            Diff::new(entry!(
                0x00ae_8770,
                bsaudiomanager::bs_debug_sound_info_constructor(
                    Ptr<BSDebugSoundInfo>,
                )
                    -> Ptr<BSDebugSoundInfo>
            ))
            .family(&BS_AUDIO)
            .setup(|e, _| {
                engine(e);
                let record: Ptr<BSDebugSoundInfo> = e.new_object();
                let base = record.addr();
                for offset in (0..0x23c).step_by(4) {
                    e.mem.set_u32(base + offset, 0xdead_beef);
                }
                args![record].to_vec()
            })
            .run()
            .assert_same();
        }

        #[test]
        fn bs_debug_sound_info_destructor_matches() {
            Diff::new(entry!(
                0x00ae_8830,
                bsaudiomanager::bs_debug_sound_info_destructor(Ptr<BSDebugSoundInfo>)
            ))
            .family(&BS_AUDIO)
            .setup(|e, _| {
                engine(e);
                let record: Ptr<BSDebugSoundInfo> = e.new_object();
                let base = record.addr();
                for offset in (0..0x23c).step_by(4) {
                    e.mem.set_u32(base + offset, 0xdead_beef);
                }
                args![record].to_vec()
            })
            .run()
            .assert_same();
        }

        #[test]
        fn bs_debug_sound_info_operator_assign_matches() {
            Diff::new(entry!(
                0x00ae_88c0,
                bsaudiomanager::bs_debug_sound_info_operator_assign(
                    Ptr<BSDebugSoundInfo>,
                    Ptr<BSDebugSoundInfo>,
                )
                    -> Ptr<BSDebugSoundInfo>
            ))
            .family(&BS_AUDIO)
            .setup(|e, _| {
                engine(e);
                install_strcpy(e);
                let to: Ptr<BSDebugSoundInfo> = e.new_object();
                let from: Ptr<BSDebugSoundInfo> = e.new_object();
                e.call(0x00ae8770, &args![to]);
                e.call(0x00ae8770, &args![from]);
                e.mem.set_cstr(to.addr() + 4, b"stale");
                e.mem.set_cstr(to.addr() + 0x10c, b"stale");
                e.mem.set_cstr(from.addr() + 4, b"sound");
                e.mem.set_cstr(from.addr() + 0x10c, b"data\\file.wav");
                e.set(from, BSDebugSoundInfo::fRadiusMin, 5.0);
                e.set(from, BSDebugSoundInfo::fRadiusMax, 50.0);
                e.set(from, BSDebugSoundInfo::iStateFlags, 0x1234);
                e.set(from, BSDebugSoundInfo::iStaticAttenuation, 7);
                e.set(from, BSDebugSoundInfo::iSystemAttenuation, 8);
                e.set(from, BSDebugSoundInfo::iDistanceAttenuation, 9);
                e.set(from, BSDebugSoundInfo::locationX, 10.0);
                // A signalling NaN loaded through the x87 stack comes back quiet.
                e.mem.set_u32(from.addr() + 0x228, 0x7f80_0001);
                e.mem.set_u32(from.addr() + 0x22c, 0x7fc0_0123);
                args![to, from].to_vec()
            })
            .run()
            .assert_same();
        }

        #[test]
        fn bs_sound_info_constructor_matches() {
            Diff::new(entry!(
                0x00ae_89f0,
                bsaudiomanager::bs_sound_info_constructor(Ptr<BSSoundInfo>) -> Ptr<BSSoundInfo>
            ))
            .setup(|e, _| {
                engine(e);
                let seen = Rc::new(RefCell::new(Vec::new()));
                let log = seen.clone();
                e.register_double(DEBUG_SOUND_INFO_CONSTRUCTOR, move |_, a| {
                    log.borrow_mut().push(a.to_vec());
                    ret(a[0])
                });
                let info: Ptr<BSSoundInfo> = e.new_object();
                let base = info.addr();
                for offset in (0..0x18).step_by(4) {
                    e.mem.set_u32(base + offset, 0xdead_beef);
                }
                args![info].to_vec()
            })
            .run()
            .assert_same();
        }

        #[test]
        fn bs_sound_info_copy_constructor_matches() {
            Diff::new(entry!(
                0x00ae_8a40,
                bsaudiomanager::bs_sound_info_copy_constructor(
                    Ptr<BSSoundInfo>,
                    Ptr<BSSoundInfo>,
                ) -> Ptr<BSSoundInfo>
            ))
            .setup(|e, _| {
                engine(e);
                e.register(DEBUG_SOUND_INFO_CONSTRUCTOR, |_, a| ret(a[0]));
                let assigned = Rc::new(RefCell::new(Vec::new()));
                let log = assigned.clone();
                e.register_double(DEBUG_SOUND_INFO_ASSIGN, move |_, a| {
                    log.borrow_mut().push(a.to_vec());
                    ret(a[0])
                });
                let to: Ptr<BSSoundInfo> = e.new_object();
                let from: Ptr<BSSoundInfo> = e.new_object();
                e.set(from, BSSoundInfo::iID, 12);
                e.set(from, BSSoundInfo::fFrequency, 1.5);
                e.mem.set_u32(from.addr() + 8, 0x7f80_0042);
                e.set(from, BSSoundInfo::uiSoundType, 3);
                e.set(from, BSSoundInfo::uiDuration, 4000);
                e.set(from, BSSoundInfo::bIsPlaying, 1);
                args![to, from].to_vec()
            })
            .run()
            .assert_same();
        }

        #[test]
        fn bs_sound_info_destructor_matches() {
            Diff::new(entry!(
                0x00ae_8af0,
                bsaudiomanager::bs_sound_info_destructor(Ptr<BSSoundInfo>)
            ))
            .setup(|e, _| {
                engine(e);
                e.register(DEBUG_SOUND_INFO_DESTRUCTOR, |_, _| ret(0));
                let info: Ptr<BSSoundInfo> = e.new_object();
                let base = info.addr();
                for offset in (0..0x18).step_by(4) {
                    e.mem.set_u32(base + offset, 0xdead_beef);
                }

                args![info].to_vec()
            })
            .run()
            .assert_same();
        }

        #[test]
        fn fn_00ae8b40_matches() {
            Diff::new(entry!(
                0x00ae_8b40,
                bsaudiomanager::fn_00ae8b40(Ptr<BSSoundInfo>, u32) -> u32
            ))
            .family(&BS_AUDIO)
            .setup(|e, _| {
                engine(e);
                let info: Ptr<BSSoundInfo> = e.new_object();
                let out = e.mem.alloc(0x23c + 8);
                for index in 0..0x8f {
                    e.mem.set_u32(info.addr() + 0x18 + index * 4, 0x100 + index);
                }
                e.mem.set_u32(out + 0x23c, 0x5555);
                args![info, out].to_vec()
            })
            .run()
            .assert_same();
        }

        #[test]
        fn fn_00ae8b80_matches() {
            Diff::new(entry!(0x00ae_8b80,bsaudiomanager::fn_00ae8b80(u32) -> u8))
                .family(&BS_AUDIO)
                .setup(|e, _| {
                    engine(e);
                    args![0].to_vec()
                })
                .run()
                .assert_same();
        }

        #[test]
        fn fn_00ae8b90_matches() {
            Diff::new(entry!(0x00ae_8b90, bsaudiomanager::fn_00ae8b90(u32, u8)))
                .family(&BS_AUDIO)
                .setup(|e, _| {
                    engine(e);
                    let vtable = fake_vtable(e, 0x7200_0000);
                    let sound = fake_sound(e, &vtable, 1);
                    e.mem.set_u32(sound + SOUND_STATE_FLAGS, 0x0000_0101);
                    e.mem.set_f32(sound + SOUND_CURRENT_VOLUME, 0.75);
                    args![sound, 1].to_vec()
                })
                .run()
                .assert_same();
        }

        #[test]
        fn fn_00ae8bf0_matches() {
            Diff::new(entry!(0x00ae_8bf0, bsaudiomanager::fn_00ae8bf0(u32, u32)))
                .family(&BS_AUDIO)
                .setup(|e, _| {
                    engine(e);
                    let list = e.mem.alloc(0x14);
                    let node = e.mem.alloc(12);
                    let seen = Rc::new(RefCell::new(Vec::new()));
                    let log = seen.clone();
                    e.register_double(LIST_NEW_NODE, move |_, a| {
                        log.borrow_mut().push((LIST_NEW_NODE, a.to_vec()));
                        ret(node)
                    });
                    let log = seen.clone();
                    e.register_double(LIST_ADD_NODE_TAIL, move |_, a| {
                        log.borrow_mut().push((LIST_ADD_NODE_TAIL, a.to_vec()));
                        ret(0)
                    });
                    let slot = e.mem.alloc(4);
                    e.mem.set_u32(slot, 0xabcd);
                    args![list, slot].to_vec()
                })
                .run()
                .assert_same();
        }

        #[test]
        fn ni_t_map_base_reference_set_value_matches() {
            Diff::new(entry!(
                0x00ae_8de0,
                bsaudiomanager::ni_t_map_base_reference_set_value(u32, u32, u32, u32)
            ))
            .family(&BS_AUDIO)
            .setup(|e, _| {
                engine(e);
                let vtable = fake_vtable(e, 0x7200_0000);
                let assigned = Rc::new(RefCell::new(Vec::new()));
                let log = assigned.clone();
                e.register_double(SMART_POINTER_ASSIGN, move |e, a| {
                    let value = e.mem.u32(a[1]);
                    log.borrow_mut().push((a[0], value));
                    e.mem.set_u32(a[0], value);
                    ret(a[0])
                });
                let node = e.mem.alloc(12);
                // Two references: the assignment keeps one, the argument's goes.
                let object = counted_object(e, &vtable, 2);
                args![0, node, 77, object].to_vec()
            })
            .run()
            .assert_same();
        }

        #[test]
        fn ni_t_pointer_map_reference_delete_item_matches() {
            Diff::new(entry!(
                0x00ae_8ef0,
                bsaudiomanager::ni_t_pointer_map_reference_delete_item(u32, u32)
            ))
            .family(&BS_AUDIO)
            .setup(|e, _| {
                engine(e);
                let seen = Rc::new(RefCell::new(Vec::new()));
                let log = seen.clone();
                e.register_double(SMART_POINTER_SET, move |_, a| {
                    log.borrow_mut().push((SMART_POINTER_SET, a.to_vec()));
                    ret(0)
                });
                let log = seen.clone();
                e.register_double(LIST_NODE_FREE, move |_, a| {
                    log.borrow_mut().push((LIST_NODE_FREE, a.to_vec()));
                    ret(0)
                });
                args![0x1000, 0x2000].to_vec()
            })
            .run()
            .assert_same();
        }
    }
}
mod lifecycle {
    use super::*;
    use bsaudiomanager::{AudioLoadTask, BSAudioManager, BSSoundMessage};
    use engine_core::typed::diff::{Case, Input};
    use engine_core::types::NiTPointerMap;
    use engine_typed::bs_audio::{bsaudiomanager, BS_AUDIO};
    fn empty_map(e: &mut Engine) -> u32 {
        let map = e.mem.alloc(16);
        let table = e.mem.alloc(12);
        e.mem.set_u32(map + 4, 3);
        e.mem.set_u32(map + 8, table);
        e.register_double(0x00aa_10f0, |_, _| Ret::default());
        e.register_double(0x00aa_4060, |_, _| Ret::default());
        map
    }
    fn handle(e: &mut Engine, _: &Case) -> Vec<u32> {
        e.map(0x011f_6d98, 4);
        let audio = e.mem.alloc(56);
        e.mem.set_u32(0x011f_6d98, audio);
        let result = e.mem.alloc(12);
        e.mem.set_u32(result, 1);
        vec![e.new_object::<BSAudioManager>().addr(), result, 123, 1]
    }
    fn manager(e: &mut Engine) -> u32 {
        e.map(0x011f_426c, 12);
        e.map(0x011f_6000, 0x2000);
        e.mem.set_u32(0x011f_7078, 1);
        for a in [0x00fd_f05c, 0x00fd_f100] {
            e.register(a, |_, _| Ret::default());
        }
        0x011f_6ef0
    }
    fn map_with_node(e: &mut Engine) -> (u32, u32) {
        let map = empty_map(e);
        let node = e.mem.alloc(12);
        e.mem.set_u32(node + 4, 42);
        let table = e.mem.u32(map + 8);
        e.mem.set_u32(table, node);
        e.mem.set_u32(map + 12, 1);
        e.put_vtable(0x0090_0000, &[0, 0x0050_0004, 0x0050_0008]);
        e.mem.set_u32(map, 0x0090_0000);
        e.register(0x0050_0004, |_, _| Ret::default());
        e.register(0x0050_0008, |_, a| (a[1] == a[2]).into_ret());
        e.register_double(0x006e_5cc0, |_, _| Ret::default());
        (map, node)
    }

    #[test]
    fn construct_maps() {
        Diff::new(entry!(
            0x00ae_7b40,
            bsaudiomanager::fn_00ae7b40(Ptr<NiTPointerMap>, u32) -> Ptr<NiTPointerMap>
        ))
        .family(&BS_AUDIO)
        .setup(|e, _| {
            e.register_double(0x00aa_1070, |e, a| e.mem.alloc(a[0]).into_ret());
            e.register_double(0x00ec_61c0, |_, _| Ret::default());
            vec![e.mem.alloc(16), 3]
        })
        .run()
        .assert_same();
        Diff::new(entry!(
            0x00ae_7bc0,
            bsaudiomanager::fn_00ae7bc0(Ptr<NiTPointerMap>, u32) -> Ptr<NiTPointerMap>
        ))
        .family(&BS_AUDIO)
        .setup(|e, _| {
            e.register_double(0x00aa_1070, |e, a| e.mem.alloc(a[0]).into_ret());
            e.register_double(0x00ec_61c0, |_, _| Ret::default());
            vec![e.mem.alloc(16), 3]
        })
        .run()
        .assert_same();
        Diff::new(entry!(
            0x00ae_7c40,
            bsaudiomanager::fn_00ae7c40(Ptr<NiTPointerMap>, u32) -> Ptr<NiTPointerMap>
        ))
        .family(&BS_AUDIO)
        .setup(|e, _| {
            e.register_double(0x00aa_1070, |e, a| e.mem.alloc(a[0]).into_ret());
            e.register_double(0x00ec_61c0, |_, _| Ret::default());
            vec![e.mem.alloc(16), 3]
        })
        .run()
        .assert_same();
    }
    #[test]
    fn destroy_maps() {
        Diff::new(entry!(0x00ae_8c30, bsaudiomanager::fn_00ae8c30(u32)))
            .family(&BS_AUDIO)
            .setup(|e, _| vec![empty_map(e)])
            .run()
            .assert_same();
        Diff::new(entry!(0x00ae_8c60, bsaudiomanager::fn_00ae8c60(u32)))
            .family(&BS_AUDIO)
            .setup(|e, _| vec![empty_map(e)])
            .run()
            .assert_same();
        Diff::new(entry!(0x00ae_8ce0, bsaudiomanager::fn_00ae8ce0(u32)))
            .family(&BS_AUDIO)
            .setup(|e, _| vec![empty_map(e)])
            .run()
            .assert_same();
        Diff::new(entry!(0x00ae_8d10, bsaudiomanager::fn_00ae8d10(u32)))
            .family(&BS_AUDIO)
            .setup(|e, _| vec![empty_map(e)])
            .run()
            .assert_same();
        Diff::new(entry!(0x00ae_8d90, bsaudiomanager::fn_00ae8d90(u32)))
            .family(&BS_AUDIO)
            .setup(|e, _| vec![empty_map(e)])
            .run()
            .assert_same();
        Diff::new(entry!(0x00ae_8e70, bsaudiomanager::fn_00ae8e70(u32)))
            .family(&BS_AUDIO)
            .setup(|e, _| vec![empty_map(e)])
            .run()
            .assert_same();
    }
    #[test]
    fn delete_maps() {
        Diff::new(entry!(0x00ae_8f20,bsaudiomanager::fn_00ae8f20(u32, u32)-> u32))
            .family(&BS_AUDIO)
            .inputs(&[Input::Flag])
            .setup(|e, c| vec![empty_map(e), c.word(0)])
            .run()
            .assert_same();
        Diff::new(entry!(0x00ae_8f70,bsaudiomanager::fn_00ae8f70(u32, u32)-> u32))
            .family(&BS_AUDIO)
            .inputs(&[Input::Flag])
            .setup(|e, c| vec![empty_map(e), c.word(0)])
            .run()
            .assert_same();
        Diff::new(entry!(0x00ae_9010,bsaudiomanager::fn_00ae9010(u32, u32)-> u32))
            .family(&BS_AUDIO)
            .inputs(&[Input::Flag])
            .setup(|e, c| vec![empty_map(e), c.word(0)])
            .run()
            .assert_same();
        Diff::new(entry!(0x00ae_9060,bsaudiomanager::fn_00ae9060(u32, u32)-> u32))
            .family(&BS_AUDIO)
            .inputs(&[Input::Flag])
            .setup(|e, c| vec![empty_map(e), c.word(0)])
            .run()
            .assert_same();
        Diff::new(entry!(0x00ae_9100,bsaudiomanager::ni_t_map_base_reference_scalar_deleting_destructor(u32, u32)-> u32)).family(&BS_AUDIO).inputs(&[Input::Flag]).setup(|e,c|vec![empty_map(e),c.word(0)]).run().assert_same();
        Diff::new(entry!(0x00ae_9150,bsaudiomanager::ni_t_pointer_map_reference_scalar_deleting_destructor(u32, u32)-> u32)).family(&BS_AUDIO).inputs(&[Input::Flag]).setup(|e,c|vec![empty_map(e),c.word(0)]).run().assert_same();
    }
    #[test]
    fn replace_reference() {
        Diff::new(entry!(
            0x00ae_7cc0,
            bsaudiomanager::fn_00ae7cc0(Ptr<NiTPointerMap>, u32, u32)
        ))
        .family(&BS_AUDIO)
        .setup(|e, _| vec![map_with_node(e).0, 42, 0])
        .run()
        .assert_same();
    }
    #[test]
    fn lookup() {
        Diff::new(entry!(
            0x00ae_7e60,
            bsaudiomanager::fn_00ae7e60(Ptr<NiTPointerMap>, u32, u32) -> bool
        ))
        .family(&BS_AUDIO)
        .inputs(&[Input::Flag])
        .setup(|e, c| vec![map_with_node(e).0, 42 + c.word(0), e.mem.alloc(4)])
        .run()
        .assert_same();
    }
    #[test]
    fn iterate() {
        Diff::new(entry!(
            0x00ae_7ee0,
            bsaudiomanager::fn_00ae7ee0(Ptr<NiTPointerMap>, u32, u32, u32)
        ))
        .family(&BS_AUDIO)
        .setup(|e, _| {
            let (map, node) = map_with_node(e);
            let out = e.mem.alloc(12);
            e.mem.set_u32(out, node);
            vec![map, out, out + 4, out + 8]
        })
        .run()
        .assert_same();
    }
    // Disabled, no callback, callback failure, empty filename, and valid filename.
    fn lookup_handle(e: &mut Engine, c: &Case) -> Vec<u32> {
        let mut args = handle(e, c);
        args[3] = 0x12;
        let audio = e.mem.u32(0x011f_6d98);
        let mode = c.word(0);
        if mode != 0 {
            e.mem.set_u8(audio + 4, 1);
        }
        if mode >= 2 {
            for offset in [0x20, 0x24] {
                e.mem.set_u32(audio + offset, 0x0050_0040);
            }
            let flags = c.word(1);
            e.register_double(0x0050_0040, move |e, a| {
                e.mem.set_u8(a[1], if mode == 4 { b'x' } else { 0 });
                e.mem.set_u8(a[1] + 1, 0);
                e.mem.set_u32(a[2], flags);
                e.mem.set_u32(a[3], 7);
                (mode != 2).into_ret()
            });
        }
        // ITR can replace the filename lookup. Preserve both the rewritten flags and extra word.
        e.register_double(0x00ae_5a50, |e, a| {
            assert_eq!(a[4], 7);
            e.mem.set_u32(a[1], a[3]);
            a[1].into_ret()
        });
        args
    }
    #[test]
    fn callback_handle_lookup() {
        Diff::new(entry!(
            0x00ae_5680,
            bsaudiomanager::bs_audio_manager_get_sound_handle_by_name(
                Ptr<BSAudioManager>,
                Ptr<BSSoundHandle>,
                u32,
                u32,
            )
                -> Ptr<BSSoundHandle>
        ))
        .inputs(&[
            Input::Of(&[0, 1, 2, 3, 4]),
            Input::Of(&[0, 1, 0x0800_0000, 0x0200_0000, 0x0400_0000]),
        ])
        .setup(lookup_handle)
        .run()
        .assert_same();
        Diff::new(entry!(
            0x00ae_5870,
            bsaudiomanager::bs_audio_manager_get_sound_handle_by_numeric_id(
                Ptr<BSAudioManager>,
                Ptr<BSSoundHandle>,
                u32,
                u32,
            )
                -> Ptr<BSSoundHandle>
        ))
        .inputs(&[
            Input::Of(&[0, 1, 2, 3, 4]),
            Input::Of(&[0, 1, 0x0800_0000, 0x0200_0000, 0x0400_0000]),
        ])
        .setup(lookup_handle)
        .run()
        .assert_same();
    }
    #[test]
    fn disabled_filename() {
        Diff::new(entry!(
            0x00ae_5a50,
            bsaudiomanager::bs_audio_manager_get_sound_handle_by_filename(
                Ptr<BSAudioManager>,
                Ptr<BSSoundHandle>,
                u32,
                u32,
                u32,
            )
                -> Ptr<BSSoundHandle>
        ))
        .family(&BS_AUDIO)
        .setup(|e, c| {
            let mut a = handle(e, c);
            a.push(0);
            a
        })
        .run()
        .assert_same();
    }
    #[test]
    fn remove_task() {
        Diff::new(entry!(
            0x00ae_6f10,
            bsaudiomanager::bs_audio_manager_remove_load_task(Ptr<BSAudioManager>, u32)
        ))
        .family(&BS_AUDIO)
        .setup(|e, _| vec![manager(e), 123])
        .run()
        .assert_same();
    }
    #[test]
    fn finish_task() {
        Diff::new(entry!(
            0x00ae_7360,
            bsaudiomanager::audio_load_task_finish(Ptr<AudioLoadTask>)
        ))
        .family(&BS_AUDIO)
        .setup(|e, _| {
            manager(e);
            vec![e.new_object::<AudioLoadTask>().addr()]
        })
        .run()
        .assert_same();
    }
    #[test]
    fn cancel_task() {
        Diff::new(entry!(
            0x00ae_7390,
            bsaudiomanager::audio_load_task_cancel(Ptr<AudioLoadTask>, u32, u32)
        ))
        .family(&BS_AUDIO)
        .setup(|e, _| {
            manager(e);
            vec![e.new_object::<AudioLoadTask>().addr(), 0, 0]
        })
        .run()
        .assert_same();
    }
    #[test]
    fn open_sound() {
        Diff::new(entry!(
            0x00ae_7050,
            bsaudiomanager::audio_load_task_run(Ptr<AudioLoadTask>)
        ))
        .family(&BS_AUDIO)
        .setup(|e, _| {
            let task = e.new_object::<AudioLoadTask>();
            let sound = e.mem.alloc(0x200);
            e.set(task, AudioLoadTask::pSound, sound);
            e.mem.set_u32(sound, 0x0090_0000);
            e.put_vtable(0x0090_0000, &[0, 0, 0, 0, 0, 0, 0, 0, 0, 0x0050_0024]);
            e.register(0x0050_0024, |_, _| true.into_ret());
            vec![task.addr()]
        })
        .run()
        .assert_same();
    }
    #[test]
    fn debug_list() {
        Diff::new(entry!(
            0x00ae_5ff0,
            bsaudiomanager::bs_audio_manager_get_debug_string(Ptr<BSAudioManager>, u32) -> u32
        ))
        .family(&BS_AUDIO)
        .setup(|e, _| {
            let m = manager(e);
            e.register_double(0x00aa_3e40, |e, a| e.mem.alloc(a[1]).into_ret());
            vec![m, 99]
        })
        .run()
        .assert_same();
    }
    #[test]
    fn process_message() {
        Diff::new(entry!(
            0x00ad_f080,
            bsaudiomanager::fn_00adf080(Ptr<BSAudioManager>, Ptr<BSSoundMessage>) -> bool
        ))
        .family(&BS_AUDIO)
        .inputs(&[Input::Flag, Input::Flag])
        .setup(|e, c| {
            e.register(0x00fd_f060, |_, _| 42u32.into_ret());
            let m = manager(e);
            let msg = e.new_object::<BSSoundMessage>();
            e.set(
                msg,
                BSSoundMessage::msg,
                if c.word(0) == 0 { 6 } else { 54 },
            );
            if c.word(1) != 0 {
                e.set_jip_patches(engine_core::extend::jip_patches::FIXES);
            }
            e.on_site_for_test(0x00ae_5648, |e, a| {
                assert_eq!(a[0], 0x011f_6ef0);
                assert_eq!(e.mem.u32(a[1]), 54);
                e.mem.set_u32(a[1] + 8, 0x1234);
                Some(1)
            });
            vec![m, msg.addr()]
        })
        .run()
        .assert_same();
    }
}
