//! The game's own code, started inside nv-rs.
//!
//! The engine crate holds FalloutNV.exe 1.4.0.525 translated function by
//! function on a model of the game's memory (docs/ENGINE_CRATE.md). This
//! crate starts it for the running game: it finds the player's own
//! FalloutNV.exe in the installation that holds `Data`, refuses any build
//! but 1.4.0.525 (the one every translated address belongs to), maps the
//! executable's data sections (read-only use of the file: nothing is
//! written to the installation, nothing from it is stored), runs the
//! executable's static initializers as `__cinit` does before `WinMain`
//! ([`engine::static_init`]) and the allocator start-up the game runs before
//! any form exists.
//!
//! The engine is not `Send`, `Sync` or `Clone` (its memory and test doubles
//! are `Rc<RefCell<..>>`); a [`Host`] is owned by one thread (nv-viewer's main
//! thread). What it is connected to: docs/ENGINE_CRATE.md
//! ("In the running game").

pub mod cell_entry_wait;
pub mod cell_offsets;
pub mod crash_fixes;
pub mod direct_files;
pub mod draw_thread;
pub mod fader_cover;
pub mod first_profile;
pub mod fixes;
pub mod form_types;
pub mod frame_log;
pub mod full_screen;
pub mod game_file;
pub mod game_ini;
pub mod grid_shift_wait;
pub mod half_loaded_move;
pub mod hitch_log;
pub mod launcher;
pub mod mod_files;
pub mod mod_fit_worn;
pub mod native_inflate;
pub mod patch_data;
pub mod pause_backdrop_covers;
pub mod phys_blend;
pub mod player_high_process;
pub mod player_move;
pub mod quit_audio_stop;
pub mod report_place;
pub mod save_out;
pub mod scene_light;
#[cfg(test)]
mod start_up_tests;
pub mod topic_index;
pub mod uncap;

use engine::Engine;
use std::path::{Path, PathBuf};

/// The game's translated code, started on the player's executable.
pub struct Host {
    /// Boxed so it never moves: the thread host's coroutines keep the address they were
    /// first handed (`engine::thread_host`), and a game thread started during [`Host::start`]
    /// runs again after the engine went into the `Host`.
    pub engine: Box<Engine>,
    /// The executable whose data sections are mapped.
    pub exe: PathBuf,
    /// What the static initializers' run did (entries run, skipped).
    pub static_init: engine::static_init::Report,
    /// The player's movement through the game's code, and what it
    /// reached that isn't translated ([`player_move`]).
    pub movement: player_move::PlayerMovement,
    /// `NiInit` (`00aa20b0`) at start-up: `None` when it ran to the end, else why
    /// not (not translated yet, or where it stopped; its misses are in
    /// [`Host::movement`] under the stage `niinit`).
    pub ni_init: Option<String>,
    /// What runs when the game's `main` ends its frames (it returned, it called `ExitProcess`, it
    /// stopped: [`player_move::MainEnd`]): called once, from the host call in which they ended
    /// ([`Host::end_if_main_ended`]). The host itself never ends the process; the viewer sets
    /// this to end the run as the original's process ends, with the game's own window.
    pub at_main_end: Option<AtMainEnd>,
}

/// [`Host::at_main_end`]: given the host and how main's frames ended.
pub type AtMainEnd = Box<dyn FnOnce(&Host, player_move::MainEnd)>;

/// A frame of main's still in flight ([`Host::begin_main_frame`]) ends before the engine goes:
/// main's OS thread holds its address until then. An end of main's frames found there goes to
/// [`Host::at_main_end`] as from any other [`Host::join`].
impl Drop for Host {
    fn drop(&mut self) {
        self.join();
    }
}

/// The rows and the built-in extenders, in their order (`start_up_tests` pins it): the rows first,
/// since a row may set a flag an extender reads as it installs (`NV_JIP_INSTALLED` for JIP), and the
/// extenders' wraps go over what the rows registered.
pub(crate) fn install_rows_and_extenders(engine: &mut Engine, choice: &fixes::Choice) {
    // What differs from the exe in this run, registered over the translations (docs/FIXES.md).
    fixes::install(engine, choice);
    // zlib's inflate on the host decoder (unless `NV_NATIVE_INFLATE=0`): the same bytes out, in every
    // preset, since it changes no behaviour, only the time a compressed file takes.
    if native_inflate::wanted() {
        native_inflate::install(engine);
    }
    // Full screen asked is drawn in the borderless window over the monitor, in every preset:
    // nv-rs offers no exclusive full-screen device yet ([`full_screen`]).
    full_screen::install(engine);
    // A card other than the one `FalloutPrefs.ini` names is named there, as the game's launcher
    // names it, in every preset: nv-rs starts no launcher, and `main` stopped its workers for
    // good before asking for one ([`launcher`], issue #935).
    launcher::install(engine);
    // xNVSE built in, in every preset (ADR-0016): after the rows, so its wraps wrap what is
    // registered. Vanilla content calls no extender opcode, and every change it makes to
    // vanilla commands is a row.
    nvse::install(engine);
    // JIP LN NVSE, xNVSE's plugin, right after it: its command slots, answering "not
    // installed" unless the row `NV_JIP_INSTALLED` (on in the fixes preset, set by
    // `fixes::install` above) switched it on (`crates/jip`).
    jip::install(engine);
    // JohnnyGuitar NVSE's editor ids, when their row is on (the fixes preset): xNVSE loads
    // johnnyguitarnvse.dll after jip_nvse.dll (`crates/johnnyguitar`); after JIP, so its light
    // slots stay JIP's.
    johnnyguitar::install(engine);
    // ShowOff NVSE, when its row `NV_SHOWOFF_INSTALLED` is on (off in every preset): xNVSE loads
    // ShowOffNVSE.dll after johnnyguitarnvse.dll (`crates/showoff`).
    showoff::install(engine);
    // UI Organizer, when its row is on: after JIP, as xNVSE loads ui_organizer.dll after
    // jip_nvse.dll (`crates/uio`).
    uio::install(engine);
}

/// The start-up log's lines on JIP's state, after it installed (`row_on`: its row asked for it;
/// `answers_installed`: it does): none when it is off as asked or on as asked. (With real threads
/// JIP's own data no longer makes a thread wait: its aux variables and item data have their own
/// locks, and xNVSE's string variables (which `AuxVarGetFltCond` reads its name from) theirs. A
/// mod's event script run from another thread (JIP's actor, world and UI event hooks) still takes
/// xNVSE's shared state and waits for the main thread a moment; docs/FIXES.md and the INI row say
/// so, the log does not.)
pub(crate) fn jip_start_lines(row_on: bool, answers_installed: bool) -> Vec<String> {
    let mut lines = Vec::new();
    if row_on && !answers_installed {
        lines.push(
            "JIP LN NVSE: its row is on but JIP installed before reading it: it answers \"not installed\""
                .to_string(),
        );
    }
    lines
}

impl Host {
    /// Starts the game's code for the installation whose `Data` folder is
    /// `data`: its `FalloutNV.exe` ([`engine::exe::installed_exe`]),
    /// checked to be 1.4.0.525 ([`engine::exe::checked_sections`], the check
    /// `engine::exe::verify` makes) and mapped; then the static initializers
    /// ([`engine::static_init::run`], in `__cinit`'s order, the untranslated
    /// ones skipped and counted), the memory manager's among them replaced by
    /// [`start_allocator`] ([`STAND_INS`]); then the game objects forms need
    /// when they are made ([`start_game_objects`]). The error says which file and why (missing,
    /// not a PE file, another build).
    pub fn start(data: &Path) -> Result<Host, String> {
        Host::start_with(data, &fixes::Choice::vanilla())
    }

    /// [`Host::start`] with the [`fixes::Choice`] the player's settings give, bound before the
    /// game's first frame.
    pub fn start_with(data: &Path, choice: &fixes::Choice) -> Result<Host, String> {
        let exe = game_exe(data);
        if !exe.is_file() {
            return Err(format!(
                "{}: not found. nv-rs reads the game's own FalloutNV.exe (version \
                 1.4.0.525) from the installation whose Data folder it is given.",
                exe.display()
            ));
        }
        // Linux and macOS: the program builds there, but the game does not run yet. The exe's
        // version is checked first, so a wrong FalloutNV.exe is said as such (status 1, a report
        // asked) and not as the expected stop (review of #631, round 5).
        #[cfg(not(windows))]
        stop_off_windows(&exe, &engine::exe::verify)?;
        // Linux and macOS: the game's code page, chosen before anything turns a name or a text
        // (the exe's own path, the save guard, the mod files, the INIs the extenders read, the
        // machine table's `GetACP`), so the whole run has one page.
        #[cfg(not(windows))]
        choose_code_page()?;
        // Off Windows, where the start goes on: what this build is, in the log (and on screen).
        #[cfg(not(windows))]
        eprintln!("{}", first_starts(cfg!(target_arch = "x86_64")));
        // Off Windows the save guard's look at the player's folders starts now, off the frames
        // (nothing on Windows).
        save_out::prepare(data);
        let mut engine = Box::new(Engine::with_exe(&exe)?);
        // Mods' own files (JIP's INI and file commands) kept beside the saves, never
        // in the game's folder (`mod_files`).
        engine_platform::mod_files::set_folder(&mut engine, mod_files::folder(data));
        // The play loop's patches (`crates/play-patch`, empty on main) replace the entries with
        // the same addresses.
        for (address, function) in play_patch::funcs() {
            engine.register(address, function);
        }
        install_rows_and_extenders(&mut engine, choice);
        eprintln!("{}", choice.describe());
        let jip_state = {
            let jip = engine.ext::<jip::Jip>();
            (jip.row_on, jip.answers_installed)
        };
        for line in jip_start_lines(jip_state.0, jip_state.1) {
            eprintln!("{line}");
        }
        if let Some(note) = &choice.ini_note {
            eprintln!("{note}");
        }
        if let Some(note) = fixes::play_run_taken_as_test(choice, |name| std::env::var(name).ok()) {
            eprintln!("{note}");
        }
        // Windows told the game is not background work, so a window that is not the active one
        // keeps the full-speed cores (`qos`; `fixes::Choice::not_background`: on by default in
        // every run and preset; `bNotBackground=0` in Fallout.ini's `[nv-rs Threads]` or
        // `NV_NOT_BACKGROUND=0` turns it off). Before any thread of the port's starts: each makes
        // its own call when this turned it on. One line either way.
        eprintln!(
            "{}",
            qos::apply_at_start(choice.not_background, choice.not_background_by)
        );
        // The game's clock (`GetTickCount`, `timeGetTime`, `QueryPerformanceCounter`) runs with
        // the real time from here on, `Sleep` moving it on too (`Engine::clock_now_ms`).
        // `NV_REPEATABLE=FRAMES` (a test mode, [`repeatable_frames`]): a virtual clock instead, the
        // threads stepped whatever `NV_THREADS` says, the run ended after FRAMES of main's frames.
        let repeatable = repeatable_frames()?;
        if let Some(frames) = repeatable {
            engine.start_repeatable_clock();
            eprintln!(
                "NV_REPEATABLE: a repeatable run of {frames} main frames: virtual clock, stepped threads, \
                 fixed wall clock and process id, queries waited for, window handles left out of NV_D3D9_RECORD"
            );
        } else {
            engine.start_real_clock();
        }
        // The system's own pads behind the game's XInput (`engine_platform::xinput`), one line
        // saying which, before the game's start asks for them; none in a repeatable run, which a
        // pad plugged into the machine must not change. The game's Controls settings ("360
        // Controller", vibration) still decide.
        if let Some(line) = take_pads(
            &mut engine,
            repeatable.is_some(),
            engine_platform::xinput::use_system_pads,
        ) {
            eprintln!("{line}");
        }
        // Windows' pointer speed, which the game's menu cursor follows (it reads it at its input
        // start): the player's own on Windows, only read; off Windows, and in a repeatable run (a
        // test, the same on every machine), Windows' default 10. One line.
        if let Some(line) = take_pointer_speed(
            &mut engine.kernel.pointer_speed,
            repeatable.is_some(),
            engine_platform::window::pointer_speed,
        ) {
            eprintln!("{line}");
        }
        // How the game's threads run (`engine::thread_host::Scheme`), in `NV_THREADS`'s words
        // (`fixes::Choice::threads`: a test without `NV_THREADS` always runs them stepped). In
        // play by default real, side by side (started before the C runtime, below).
        // `NV_THREADS=stepped` runs them one at a time: a signal from the main thread runs the
        // threads it wakes soon after (`NV_WAKE_DELAY` calls later, at main's next platform
        // call), a used-up slice ends at the next blocking call (a wait or sleep; 50 slices at
        // most) and game threads' timed waits time out. `NV_THREADS=slice` keeps the stepped
        // scheme before; `NV_THREADS=` with any of `nowake`, `platformcall` (slices end at any
        // platform call) or `anycall`, `notimeout` changes parts; `shuffle:SEED` draws the
        // switch points from a seed (the race tests).
        engine.kernel.threads.scheme =
            engine::thread_host::Scheme::from_name(Some(if repeatable.is_some() {
                "stepped"
            } else {
                &choice.threads
            }))?;
        if let Some(delay) = std::env::var("NV_WAKE_DELAY")
            .ok()
            .and_then(|v| v.trim().parse().ok())
        {
            engine.kernel.threads.wake_delay = delay;
        }
        // `NV_MOVE_THREADS`: who ran when, printed with the status line (a batch of direct calls
        // checks it against the batch before, ADR-0014).
        if std::env::var_os("NV_MOVE_THREADS").is_some() {
            engine.kernel.threads.order = Some(Vec::new());
        }
        // The game's threads take turns every `NV_SLICE` calls (200000 unless set; 0: only at
        // waits and sleeps), as they would run side by side on Windows
        // (`engine::thread_host::preempt`).
        let slice = std::env::var("NV_SLICE")
            .ok()
            .and_then(|v| v.parse().ok())
            .unwrap_or(200_000u64);
        if slice != 0 {
            engine::thread_host::start_slicing(&mut engine, slice);
        }
        // The real Direct3D 9 calls (`NV_D3D9=real`) on a render thread of their own, play's
        // default (`fixes::Choice::render_thread`: a test without `NV_RENDER_THREAD` runs
        // without it); `NV_RENDER_THREAD=0` makes them on the game's threads.
        engine_platform::d3d9real::want_render_thread(&mut engine, choice.render_thread);
        if let Some(dir) = wgpu_cache_path() {
            engine_platform::d3d9real::want_wgpu_cache(&mut engine, dir);
        }
        // The borderless window (`fixes::Choice::borderless`: `NV_BORDERLESS`; else, in a
        // launcher's play run, Fallout.ini's `[nv-rs Display] bBorderless` or play's default, on).
        // A test or script without the variable makes no choice: the window as the game makes it.
        if let Some(on) = choice.borderless {
            engine_platform::d3d9real::want_borderless(on);
        }
        // The frame-rate counter from the start (`fixes::Choice::show_frame_rate`: `NV_SHOW_FPS`; else,
        // in a launcher's play run, Fallout.ini's `[nv-rs Display] bShowFrameRate`; off by default).
        // F11 in the game shows or hides it either way.
        engine_platform::d3d9real::want_frame_rate(choice.show_frame_rate);
        // Who draws (`fixes::Choice::renderer`: in a launcher's play run, Fallout.ini's
        // `[nv-rs Display] sRenderer`, Vulkan by default); `NV_D3D9`, when it names a backend,
        // decides instead. A test or script without `NV_D3D9` makes no choice: nothing draws.
        if let Some(renderer) = choice.renderer {
            use engine_platform::d3d9real::{want_backend, Backends};
            want_backend(match renderer {
                fixes::Renderer::Vulkan => Backends::Wgpu,
                fixes::Renderer::D3d9 => Backends::Real,
            });
        }
        // From here the run's renderer is chosen: the display part of the machine table may be
        // made ([`display_table_text`] refuses before).
        RENDERER_CHOSEN.store(true, std::sync::atomic::Ordering::Relaxed);
        // The new lighting ([`want_new_lighting`]): set now the renderer is chosen.
        want_new_lighting(&mut engine, choice, engine_platform::d3d9real::backends());
        // The world's still lit objects drawn from kept records (`engine_core::draw_items`, off by default):
        // set before the game makes its device, whose backend is then made for them.
        engine_core::draw_items::set_mode(choice.draw_items);
        if choice.draw_items != engine_core::draw_items::Mode::Off {
            eprintln!(
                "nv-rs: the world's still lit objects drawn from kept records: {:?} (sDrawItems, NV_DRAW_ITEMS)",
                choice.draw_items
            );
        }
        // `NV_SOUND=out`: the game's sound on the player's default device, from when the game
        // makes its DirectSound device on; `NV_SOUND_RECORD=FILE.wav` also records what goes
        // to the device, with a log of what started when (`FILE.log`). Off by default.
        // `NV_SOUND=device` keeps the device's pace instead of the game's clock.
        // A window that is never shown (`NV_D3D9_HIDDEN=1`) is always a test run's: its sound
        // never reaches the speakers ([`sound_choice`]).
        let record = std::env::var_os("NV_SOUND_RECORD").map(std::path::PathBuf::from);
        match sound_choice(
            std::env::var("NV_SOUND").ok().as_deref(),
            record.is_some(),
            std::env::var("NV_D3D9_HIDDEN").ok().as_deref() == Some("1"),
        ) {
            SoundChoice::None => {}
            SoundChoice::Off => eprintln!("sound off: the window is hidden"),
            SoundChoice::Out {
                device_paced,
                muted,
            } => {
                if muted {
                    eprintln!(
                        "sound off: the window is hidden (NV_SOUND_RECORD records the mix; the speakers get silence)"
                    );
                    engine_platform::sound_out::mute_device();
                }
                engine_platform::dsound::want_output(&mut engine, record, device_paced);
            }
        }
        let mut movement = player_move::PlayerMovement::default();
        // Diagnostics: with `NV_MOVE_PROBE` set, start-up's `__mtinit` and `NiInit` are probe
        // runs too (they go on past misses with zero results and record them all).
        movement.probe = std::env::var_os("NV_MOVE_PROBE").is_some();
        // Real threads (play's default, `fixes::PLAY_THREADS`; `NV_THREADS=real`): the game's
        // threads run side by side from the C runtime's start-up on, as on Windows (the game
        // makes one before `main`), each on its own core (`engine::real_threads`); a diagnostic
        // keeps them stepped. Only with the game's own `main`.
        if engine.kernel.threads.scheme.real && engine.is_translated(WIN_MAIN) {
            // The movement's per-stage diagnostics go on the main thread's engine only, after
            // this: they need stepped threads, as the engine's own do.
            let stepped_only = [
                "NV_MOVE_TRACE",
                "NV_MOVE_CALL_PROFILE",
                "NV_MOVE_CALL_BUDGET",
            ]
            .into_iter()
            .find(|v| std::env::var_os(v).is_some());
            match stepped_only {
                Some(v) => {
                    eprintln!("NV_THREADS=real: {v} needs stepped threads (they run stepped)")
                }
                None => match engine::real_threads::start(&mut engine) {
                    Ok(()) => {
                        eprintln!("threads: real (NV_THREADS=stepped runs them one at a time)")
                    }
                    Err(why) => eprintln!("{why}"),
                },
            }
        }
        // Either way the log says how the threads run (an F12 report carries it).
        if engine.real.is_none() {
            eprintln!("threads: stepped (NV_THREADS=real runs them side by side)");
        }
        start_crt_heap(&mut engine, &mut movement);
        start_crt_threads(&mut engine, &mut movement);
        start_crt_io(&mut engine, &mut movement);
        // The machine table before the C initializers: `__get_sse2_info` (`00ed1927`, from
        // the initializer `00ed454f`) asks the processor, which the table answers.
        load_adapter_table(&mut engine, data)?;
        start_cinit_float(&mut engine, &mut movement);
        let static_init = engine::static_init::run(&mut engine, &STAND_INS);
        // A skipped initializer leaves its global (a setting among them) unbuilt, silently
        // null for the code that reads it later: a strict run names each one on stderr.
        if !movement.probe {
            for line in static_init.skip_lines(&engine::static_init::table()) {
                eprintln!("static initializer skipped: {line}");
            }
        }
        let ni_init = if engine.is_translated(WIN_MAIN) {
            // The game's own `main` (`WinMain`, after the CRT start-up above) as its main
            // thread: `NiInit`, the INI files, the window, `Main`, the renderer, the scene
            // graph, the world, then its message loop, one frame per `Host::main_frame`.
            movement.start_main(&mut engine);
            None
        } else {
            let ni_init = start_ni(&mut engine, &mut movement);
            // `main` after `NiInit`: `Main::Main`, the renderer (its FPU side here), the scene
            // graph and `InitTES`'s `TES` (the movement's start-up stages).
            movement.start_up(&mut engine, start_renderer_fpu);
            ni_init
        };
        // `TES::TES` makes the save/load game singleton (`011ddf38`); when it stopped before
        // that, the host makes it as before ([`start_game_objects`]), for the forms.
        if engine.mem.u32(SAVE_LOAD_GAME) == 0 {
            start_game_objects(&mut engine);
        }
        Ok(Host {
            engine,
            exe,
            static_init,
            movement,
            ni_init,
            at_main_end: None,
        })
    }

    /// The start-up diagnostic line.
    pub fn describe(&self) -> String {
        format!(
            "Game code: {} (1.4.0.525), {} translated functions; static initializers: \
             {} run from the table, {} by address, {} by platform code, {} skipped \
             (not translated yet); NiInit: {}.",
            self.exe.display(),
            self.engine.translated_count(),
            self.static_init.rows,
            self.static_init.translated,
            self.static_init.platform,
            self.static_init.skipped(),
            match &self.ni_init {
                None => "ran".to_string(),
                Some(why) => format!("not run ({why})"),
            }
        )
    }
}

/// `NV_REPEATABLE=FRAMES` (a test mode, never play; docs/PLAYTESTING.md): a run that two runs of
/// the same exe with the same settings and scripted input repeat exactly, down to the bytes of
/// `NV_D3D9_RECORD`, ending after FRAMES of main's frames ([`Host::repeatable_end`]). `None`
/// when unset or empty; a value that is not a positive number stops the start.
pub fn repeatable_frames() -> Result<Option<u64>, String> {
    match std::env::var("NV_REPEATABLE") {
        Ok(v) if !v.trim().is_empty() => match v.trim().parse::<u64>() {
            Ok(n) if n > 0 => Ok(Some(n)),
            _ => Err(format!(
                "NV_REPEATABLE={v}: give the number of main frames the run lasts"
            )),
        },
        _ => Ok(None),
    }
}

impl Host {
    /// `NV_REPEATABLE=FRAMES`: true once main's FRAMES frames have run; the Direct3D 9 record
    /// (`NV_D3D9_RECORD`) and the sound's (`NV_SOUND_RECORD`) are written out first, so the
    /// caller can end the process.
    pub fn repeatable_end(&mut self) -> bool {
        static FRAMES: std::sync::OnceLock<Option<u64>> = std::sync::OnceLock::new();
        let Some(frames) = *FRAMES.get_or_init(|| repeatable_frames().ok().flatten()) else {
            return false;
        };
        if self.movement.main_frames < frames {
            return false;
        }
        self.join();
        engine_platform::d3d9real::finish_recording(&mut self.engine);
        // The sound's recording too (`NV_SOUND_RECORD`): its WAV headers name every frame.
        engine_platform::dsound::finish_recording(&mut self.engine);
        // The saves the run wrote, all on disk before the process ends (`NV_SAVE_OUT`).
        save_out::finish(&self.engine);
        if let Some(line) = engine::typed::dual_line(&self.engine) {
            eprintln!("{line}");
        }
        eprintln!("NV_REPEATABLE: {frames} main frames run; the run ends");
        true
    }
}

/// The process status `nv-viewer` ends with for [`not_provided_here`]'s stop (sysexits'
/// EX_UNAVAILABLE): the game was found but does not run on this system yet. Expected in the
/// Linux and macOS previews, so play.sh says it needs no report (`NOT_PROVIDED_STATUS` there).
pub const NOT_PROVIDED_STATUS: i32 = 69;

/// The process status for an error of [`Host::start_with`] or [`check_installation`]:
/// [`NOT_PROVIDED_STATUS`] for the stop off Windows (any [`not_provided_on`] refusal: a processor
/// other than x86-64 and Apple silicon, ARM Linux included), 1 for any other.
pub fn error_status(err: &str) -> i32 {
    if err.starts_with(REFUSAL_START) {
        NOT_PROVIDED_STATUS
    } else {
        1
    }
}

/// How every refusal of [`not_provided_on`] begins (and nothing else the start says).
const REFUSAL_START: &str = "nv-rs does not run the game on this system yet: ";

/// The line a Linux start and `--check` say where the start is not refused: what this build is
/// and is not (review of #687).
#[cfg_attr(windows, allow(dead_code))]
const FIRST_STARTS: &str = "nv-rs on this system: built and unit-tested here, but never started \
     with the game's files before. Known to be missing: sounds at rates other than the sound \
     device's are not heard until the game first changes a sound's pitch, pop-up warnings are log \
     lines, a mod's loose HLSL shaders stop the game. Please report any stop with this log.";

/// What a start off Windows says it is: [`FIRST_STARTS`], and on a processor other than x86-64
/// (Apple silicon) that the game's maths there differs from a PC's in the last bits
/// (`engine_core::x87` software path, the quick estimates of `engine_core::estimate`).
#[cfg_attr(windows, allow(dead_code))]
fn first_starts(x86_64: bool) -> String {
    if x86_64 {
        FIRST_STARTS.to_string()
    } else {
        format!(
            "{FIRST_STARTS} On this processor: builds and passes unit tests on Apple silicon; \
             maths differs from a PC's in the last bits in a few functions; never started with \
             the game."
        )
    }
}

/// [`Host::start_with`] and [`check_installation`] off Windows: what is still Windows-only on this
/// system, which refuses every start (and `--check`) instead of a run that would go on without it
/// and fail somewhere less clear. On Linux on x86-64 nothing known is: the game's paths and file
/// listings (`engine_platform::host_paths`), the sound on the speakers, this machine's tables
/// (`engine_platform::machine_table`, the sound's `engine_platform::dsound::fixed_table`), the code
/// pages of the game's languages (`engine_platform::code_page`) and the game's window with its
/// mouse and keyboard (winit, X11 and Wayland) are provided, so the start goes on (built and unit
/// tested there; not yet started with the game's files). Not provided there and not refused: the
/// D3DX shader compiler, which only shaders missing from the game's shader packages reach (a run
/// that reaches it stops there, naming it). macOS goes on too: its window runs on the main thread
/// (`run_on_main_thread`). On Apple silicon (aarch64 on macOS) the start goes on as well: the
/// game's x87 maths runs in software there (`engine_core::x87`, exact except the transcendentals'
/// last bits) and the quick estimates on the measured model (`engine_core::estimate`), so the maths
/// differs from a PC's in the last bits only ([`first_starts`] says so). Any other processor, and
/// ARM Linux, is refused: nothing has been built or tested for them.
#[cfg(any(not(windows), test))]
fn not_provided_here() -> Result<(), String> {
    not_provided_on(std::env::consts::ARCH, std::env::consts::OS)
}

/// The game's code page on Linux and macOS (`engine_platform::code_page`): `NV_CODE_PAGE` (1252
/// unless it names 1250 or 1251), set for the whole run and said in the log. A value that names
/// no provided page stops the start with a line saying which values are taken (the player sees
/// it where the start's errors are shown, not only in the log).
#[cfg(not(windows))]
fn choose_code_page() -> Result<(), String> {
    let page = engine_platform::code_page::chosen(std::env::var("NV_CODE_PAGE").ok().as_deref())?;
    engine_platform::code_page::set_game_page(page);
    eprintln!("code page: {page} (NV_CODE_PAGE)");
    Ok(())
}

/// Off Windows, the start's and `--check`'s stop: `exe` checked by `verify` first (a wrong
/// FalloutNV.exe is said as such, status 1), then [`not_provided_here`] (status 69).
#[cfg(not(windows))]
fn stop_off_windows(
    exe: &Path,
    verify: &dyn Fn(&Path) -> Result<(), String>,
) -> Result<(), String> {
    verify(exe)?;
    not_provided_here()
}

/// [`not_provided_here`]'s answer for the processor `arch` on the system `os`
/// (`std::env::consts::ARCH`, `OS`): x86-64 goes on (Linux, macOS), aarch64 on macOS only (Apple
/// silicon: built and unit-tested on CI's Mac); anything else, ARM Linux included (never built
/// or tested), is refused, naming the processor and the system.
#[cfg(any(not(windows), test))]
fn not_provided_on(arch: &str, os: &str) -> Result<(), String> {
    match (arch, os) {
        ("x86_64", _) | ("aarch64", "macos") => Ok(()),
        (arch, os) => Err(format!(
            "{REFUSAL_START}nothing has been built or tested for this processor on this system \
             ({arch}, {os}) yet: x86-64, and Apple silicon on macOS, are"
        )),
    }
}

/// The installation's `FalloutNV.exe` beside the `Data` folder `data`
/// ([`engine::exe::installed_exe`]). Off Windows its name is matched without case by the game's
/// own path rule (`engine_platform::host_paths::stored_name`: the exact name when there, else the
/// first that differs only in case), as the finder and play.sh take a `Data` folder in any case:
/// a copy whose exe was lower-cased (`falloutnv.exe`) is found.
pub fn game_exe(data: &Path) -> PathBuf {
    let exe = engine::exe::installed_exe(data);
    #[cfg(not(windows))]
    if let (Some(name), Some(folder)) =
        (engine_platform::host_paths::stored_name(&exe), exe.parent())
    {
        return folder.join(name);
    }
    exe
}

/// What `nv-viewer --check` reports for the installation whose `Data` folder is `data`, without
/// starting anything: an error when its `FalloutNV.exe` is missing or is not 1.4.0.525
/// ([`engine::exe::verify`]), else a line for each thing that decides how the run will go.
pub fn check_installation(data: &Path) -> Result<Vec<String>, String> {
    let exe = game_exe(data);
    if !exe.is_file() {
        return Err(format!("{}: not found", exe.display()));
    }
    // Linux and macOS: the game cannot start there yet, so the check says so, after the exe was
    // found and its version checked (a wrong build is said first); `--check` then ends with
    // [`NOT_PROVIDED_STATUS`] ([`error_status`]), which play.sh says is expected.
    #[cfg(not(windows))]
    stop_off_windows(&exe, &engine::exe::verify)?;
    #[cfg(windows)]
    engine::exe::verify(&exe)?;
    // Off Windows, where the start goes on: the code page the start will take (an unsupported
    // `NV_CODE_PAGE` stops here as it stops the start) and what this build is.
    #[cfg(not(windows))]
    let elsewhere = {
        let page =
            engine_platform::code_page::chosen(std::env::var("NV_CODE_PAGE").ok().as_deref())?;
        vec![
            format!("code page: {page} (NV_CODE_PAGE)"),
            first_starts(cfg!(target_arch = "x86_64")),
        ]
    };
    #[cfg(windows)]
    let elsewhere: Vec<String> = Vec::new();
    let converter = if engine_platform::resampler::tables().is_some() {
        "found"
    } else {
        "not found"
    };
    // Asked under this program's own name: on some devices Windows answers by the name.
    let device = match engine_platform::sound_out::device_mix() {
        None => "none".to_string(),
        Some((rate, layout)) => format!(
            "{rate} Hz, {} channels, speaker mask {:#x}, {}",
            layout.channels,
            layout.mask,
            if layout.provided() {
                "provided".to_string()
            } else {
                format!(
                    "not provided: {}",
                    engine_platform::sound_out::not_provided(layout)
                )
            }
        ),
    };
    let mut lines = vec![
        format!("game: {} is 1.4.0.525", exe.display()),
        format!("sound device: {device}"),
        format!("sound converter tables: {converter}"),
    ];
    lines.extend(elsewhere);
    Ok(lines)
}

/// `main` (Xbox PDB, `0086a850`), the game's `WinMain`.
const WIN_MAIN: u32 = 0x0086_a850;

/// Where the player's Direct3D 9 adapter table is: `NV_D3D9_ADAPTER`, else
/// `%LOCALAPPDATA%\nv-rs\d3d9_adapter.tsv` (made on this machine by `scripts/d3d9-capture`;
/// it describes the player's hardware and stays local).
pub fn adapter_table_path() -> Option<PathBuf> {
    std::env::var_os("NV_D3D9_ADAPTER")
        .map(PathBuf::from)
        .or_else(|| {
            std::env::var_os("LOCALAPPDATA")
                .map(|d| PathBuf::from(d).join("nv-rs").join("d3d9_adapter.tsv"))
        })
}

/// The machine table's text. On Windows the file at [`adapter_table_path`], when it can be read.
#[cfg(windows)]
pub fn adapter_table_text() -> Option<String> {
    std::fs::read_to_string(adapter_table_path()?).ok()
}

/// The machine table's text. On Linux and macOS the file `NV_D3D9_ADAPTER` names when it is set
/// (a test's table), else the table of this machine (`engine_platform::machine_table`), made once
/// per run from what the system reports, with the game's Documents and AppData inside nv-rs's own
/// folder ([`own_folder`], made here when missing). What could not be answered is said in the log.
/// The display and the card are not in it: [`display_table_text`], made in the start after the
/// renderer choice, so nothing here reads that choice.
#[cfg(not(windows))]
pub fn adapter_table_text() -> Option<String> {
    if let Some(path) = std::env::var_os("NV_D3D9_ADAPTER") {
        return std::fs::read_to_string(path).ok();
    }
    static TABLE: std::sync::OnceLock<String> = std::sync::OnceLock::new();
    let table = TABLE.get_or_init(|| {
        let own = own_folder();
        if let Ok(own) = &own {
            for folder in engine_platform::machine_table::game_folders(own) {
                if let Err(why) = std::fs::create_dir_all(&folder) {
                    eprintln!("machine table: {}: {why}", folder.display());
                }
            }
        }
        let (table, problems) = engine_platform::machine_table::this_machine(own);
        for line in problems {
            eprintln!("{line}");
        }
        table
    });
    Some(table.clone())
}

/// nv-rs's own folder on Linux and macOS (its saves, settings and the game's Documents and
/// AppData): Linux `$XDG_DATA_HOME/nv-rs` (a full path only), else `~/.local/share/nv-rs`; macOS
/// `~/Library/Application Support/nv-rs`. The same rule as `game_folders::own_folder` (#630), which
/// takes this place when it is merged.
#[cfg(not(windows))]
pub fn own_folder() -> Result<PathBuf, String> {
    let full = |name: &str| {
        std::env::var_os(name)
            .map(PathBuf::from)
            .filter(|p| p.is_absolute())
    };
    let home = full("HOME").ok_or("HOME is not set to a full path")?;
    if cfg!(target_os = "macos") {
        return Ok(home
            .join("Library")
            .join("Application Support")
            .join("nv-rs"));
    }
    Ok(full("XDG_DATA_HOME")
        .unwrap_or_else(|| home.join(".local").join("share"))
        .join("nv-rs"))
}

/// Where the player's D3DX texture cache is: `NV_D3DX_CACHE`, else
/// `%LOCALAPPDATA%\nv-rs\d3dx-cache` (made on this machine by `scripts/d3dx-texture-capture`
/// from the player's own textures; it stays local).
pub fn texture_cache_path() -> Option<PathBuf> {
    std::env::var_os("NV_D3DX_CACHE")
        .map(PathBuf::from)
        .or_else(|| {
            std::env::var_os("LOCALAPPDATA")
                .map(|d| PathBuf::from(d).join("nv-rs").join("d3dx-cache"))
        })
}

/// Runs what the platform layer runs before it ends the process itself (`engine_platform::on_exit`:
/// the copy-out of saves, wgpu's pipeline cache and list), for a host that ends it another way
/// (the viewer at the end of main's frames, the game's own Quit).
pub fn run_exit_hooks() {
    engine_platform::run_exit_hooks();
}

/// Ends the process with `code` once the profiler's sampler has stopped
/// (`engine_platform::end_process`): the viewer ends a run only through here, so no sample is in
/// flight when the process ends (one left the thread ending the process suspended, and the
/// process never ended, 2026-11-11).
pub fn end_process(code: i32) -> ! {
    engine_platform::end_process(code)
}

/// macOS: runs `game` (the whole program after its arguments) on a thread of its own and the
/// game's window layer on the calling thread, the program's main thread, where winit's loop must
/// run there (`engine_platform::d3d9real::run_on_main_thread`). Never returns.
#[cfg(not(windows))]
pub fn run_on_main_thread(game: Box<dyn FnOnce() + Send>) -> ! {
    engine_platform::d3d9real::run_on_main_thread(game)
}

/// Where the wgpu backend keeps the driver's compiled pipelines between runs (`d3d9-wgpu`'s
/// `cache.rs`): `NV_WGPU_CACHE`, which the launcher sets to its `userdata\machine\wgpu-cache`
/// beside the other machine files. Without it nothing is kept: no default in the player's
/// folders, and tests, scripts and agents' runs keep nothing unless they name a folder.
pub fn wgpu_cache_path() -> Option<PathBuf> {
    std::env::var_os("NV_WGPU_CACHE").map(PathBuf::from)
}

/// Gives the Direct3D 9 layer the player's adapter table ([`adapter_table_path`]) before the
/// renderer's start-up asks about the adapter. Without the file nothing is loaded: the first
/// Direct3D 9 query stops that stage and its message says how to capture the table.
/// Off Windows the table is this machine's part ([`adapter_table_text`]) and, after it, the display
/// and card part ([`display_table_text`]), made here: after the run's renderer choice. A card the
/// game cannot draw on refuses the start (the error). In a play run off Windows the first start's
/// profile files are prepared here too, from the whole table ([`first_profile::first_start`]: no
/// Play.exe there), before the game reads them.
#[cfg_attr(windows, allow(unused_variables))]
fn load_adapter_table(e: &mut Engine, data: &Path) -> Result<(), String> {
    if let Some(text) = adapter_table_text() {
        #[cfg(not(windows))]
        let text = match display_table_text()? {
            Some(display) => {
                let text = text + &display;
                if fixes::is_play_run(|name| std::env::var(name).ok()) {
                    if let (Some(documents), Some(game)) =
                        (first_profile::documents_from_table(&text)?, data.parent())
                    {
                        first_profile::first_start(&documents, game, &text)?;
                    }
                }
                text
            }
            None => text,
        };
        engine_platform::d3d9::load_adapter_table(e, &text);
    }
    if let Some(dir) = texture_cache_path() {
        engine_platform::d3dx::set_texture_cache(e, dir);
    }
    Ok(())
}

/// Set once the start has made the run's renderer choice ([`Host::start_with`]): the display part
/// of the machine table asks whether the run draws, which that choice fixes for the whole run, so
/// it must not be made before (review of #681: the settings' reading once made it first).
static RENDERER_CHOSEN: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// [`display_table_text`]'s guard: an error, never a silent "draws nothing", when the renderer has
/// not been chosen yet.
#[cfg_attr(windows, allow(dead_code))]
fn renderer_chosen_first(chosen: bool) -> Result<(), String> {
    if chosen {
        Ok(())
    } else {
        Err(
            "nv-rs: the machine table's display part was asked for before the run chose its \
             renderer (a start-up order fault in the port)"
                .into(),
        )
    }
}

/// The display and card part of the machine table on Linux and macOS
/// (`engine_platform::machine_table::this_display`), for a run that draws (the renderer chosen by
/// now: `NV_D3D9`, or the run's choice made in [`Host::start_with`] before this): `None` with a
/// test's table (`NV_D3D9_ADAPTER`), which has its own. What could not be answered is said in the
/// log; a card the game cannot draw on is the error.
#[cfg(not(windows))]
pub fn display_table_text() -> Result<Option<String>, String> {
    renderer_chosen_first(RENDERER_CHOSEN.load(std::sync::atomic::Ordering::Relaxed))?;
    if std::env::var_os("NV_D3D9_ADAPTER").is_some() {
        return Ok(None);
    }
    let (text, problems, refusal) =
        engine_platform::machine_table::this_display(engine_platform::d3d9real::wanted());
    for line in problems {
        eprintln!("{line}");
    }
    match refusal {
        Some(why) => Err(format!("nv-rs cannot draw the game here: {why}")),
        None => Ok(Some(text)),
    }
}

/// `NiInit` (`00aa20b0`), which `main` calls with 0 at `0086a9f8`, after the
/// static initializers and before `InitTES`: the Gamebryo libraries' start-up
/// (the allocator holder kept, `00aa3050`, NiMain's pre-init hook, every
/// registered library's init). Run through the movement's miss recorder
/// (stage `niinit`) so a stop is recorded and start-up goes on; `None` when it
/// ran to the end. Nothing of it is done twice by [`start_allocator`]: with
/// the holder at `011f6118` already made (by `00866690` in the game, by
/// [`start_allocator`] here) `NiInit` keeps it, and `00aa2020`, which both
/// call, runs twice in the game too (`00866690` and `NiInit`'s `00aa3050`).
pub fn start_ni(e: &mut Engine, movement: &mut player_move::PlayerMovement) -> Option<String> {
    const NI_INIT: u32 = 0x00aa_20b0;
    if !e.is_translated(NI_INIT) {
        return Some("00aa20b0 not translated yet".into());
    }
    movement
        .guarded(e, "niinit", |e| {
            e.call(NI_INIT, &[0]);
            Ok(())
        })
        .err()
}

/// The CRT's thread start-up `__mtinit` (`00ed1327`) where `mainCRTStartup` runs it: after the
/// heap's start-up and before `__cinit` runs the static initializers (the CRT heap is the
/// engine's, platform). Through the movement's miss recorder (stage `crt`); a stop is kept and
/// start-up goes on.
pub fn start_crt_threads(e: &mut Engine, movement: &mut player_move::PlayerMovement) {
    const MTINIT: u32 = 0x00ed_1327;
    let _ = movement.guarded(e, "crt", |e| {
        e.call(MTINIT, &[]);
        Ok(())
    });
}

/// The first step of `mainCRTStartup` (`00ecc3ca`): `_heap_init(1)` (`00eddb6a`), which
/// makes `_crtheap` (`HeapCreate`; the CRT's allocations themselves are the engine's heap,
/// platform); `__mtinitlocknum` and `_malloc` end the program while it is 0. A failure (0)
/// would end the process (`fast_error_exit(0x1c)`); here it is reported by the miss recorder
/// (stage `crt`) and start-up goes on.
pub fn start_crt_heap(e: &mut Engine, movement: &mut player_move::PlayerMovement) {
    const HEAP_INIT: u32 = 0x00ed_db6a;
    let _ = movement.guarded(e, "crt", |e| {
        if e.call(HEAP_INIT, &[1]).u32() == 0 {
            return Err("_heap_init answered 0".to_string());
        }
        Ok(())
    });
}

/// What `mainCRTStartup` runs after `__mtinit` (from `00ecc3ee`): `_RTC_Initialize`
/// (`00eddb1e`) and `_ioinit` (`00ed7e18`, the handle table the CRT's files use; its failure
/// would end the process with `_amsg_exit(0x1b)`, here it is reported by the miss recorder).
/// The command line and environment steps after them (`GetCommandLineA`,
/// `__crtGetEnvironmentStringsA`, `_setargv`, `_setenvp`) are not run yet. Through the
/// movement's miss recorder (stage `crt`); a stop is kept and start-up goes on.
pub fn start_crt_io(e: &mut Engine, movement: &mut player_move::PlayerMovement) {
    const RTC_INITIALIZE: u32 = 0x00ed_db1e;
    const IOINIT: u32 = 0x00ed_7e18;
    let _ = movement.guarded(e, "crt", |e| {
        e.call(RTC_INITIALIZE, &[]);
        let answer = e.call(IOINIT, &[]).i32();
        if answer < 0 {
            return Err(format!("_ioinit answered {answer}"));
        }
        Ok(())
    });
}

/// `_FPinit` (`010f1f1c`, in `.rdata`): the address of `_fpmath` (`00ec5f4d`) in the exe.
const FP_INIT: u32 = 0x010f_1f1c;
/// `__initp_misc_cfltcvt_tab` (`00ed248e`).
const INITP_MISC_CFLTCVT_TAB: u32 = 0x00ed_248e;

/// The head of `__cinit` (`00eccd14`), before its initializer tables, in its order:
/// `if (_FPinit != NULL && _IsNonwritableInCurrentImage(&_FPinit)) (*_FPinit)(floatflag)`,
/// then `__initp_misc_cfltcvt_tab`. `mainCRTStartup` passes `floatflag` 1 (`PUSH EBX` with
/// EBX 1 at `00ecc43e`). `_IsNonwritableInCurrentImage` (`00eddcc0`) is true in the game
/// (`_FPinit` lies in the image's read-only `.rdata`), so the call is made when the pointer
/// is set. `_fpmath` fills `_cfltcvt_tab` (`sscanf`'s `%f` goes through it), runs the
/// Pentium `FDIV` test and sets the default precision. Through the movement's miss recorder
/// (stage `crt`); a stop is kept and start-up goes on.
pub fn start_cinit_float(e: &mut Engine, movement: &mut player_move::PlayerMovement) {
    let _ = movement.guarded(e, "crt", |e| {
        let fp_init = e.mem.u32(FP_INIT);
        if fp_init != 0 {
            e.call(fp_init, &[1]);
        }
        e.call(INITP_MISC_CFLTCVT_TAB, &[]);
        Ok(())
    });
}

/// What creating the renderer's Direct3D device does to the main thread's FPU,
/// at the point `main` creates it: `0086b028` calls `0086d500`, whose `Init`
/// (`004da670`) creates the renderer at `004daa4c` (`NiDX9Renderer::Create`
/// `00e76210` → `NiDX9Renderer::Initialize` `00e72e60` → `CreateDevice`), after
/// `NiInit` (`0086a9f8`) and before `InitTES` (`0086b0e8`) and the AI threads
/// (`0086b12d`). The game's behaviour flags never hold
/// `D3DCREATE_FPU_PRESERVE` (`engine::units::platform::direct3d_device_created`),
/// so from here on the main thread runs at 24-bit precision (control word
/// `0x007F`, measured), as the player's mover and the character controller do
/// in the game; threads made later start at `0x027F`. The device itself is the
/// viewer's (platform).
pub fn start_renderer_fpu(e: &mut Engine) {
    engine::units::platform::direct3d_device_created(e, 0);
}

/// The save/load game singleton `BGSSaveLoadGame::Create` (`00847480`) stores (`011ddf38`).
const SAVE_LOAD_GAME: u32 = 0x011d_df38;

/// The objects of the game's start-up (`WinMain`) that making forms needs,
/// made by the game's own code. Today one: `BGSSaveLoadGame::Create`
/// (Xbox PDB, `00847480`), which `TES::TES` (`0044fb20`) calls: the save/load
/// game singleton at `011ddf38`, which every form constructor that records a
/// change (`TESForm` `00484b60`/`00484b90` → `BGSSaveLoadGame::AddChange`
/// `0084a690`) reads; the game makes it before it loads any form. The rest
/// of `TES::TES` doesn't run: eight of its callees aren't translated
/// (`00c44980`, `004ba280`, `00528cb0`, `00626fd0`, `0084fc70`, `00856380`,
/// `00c3da50`, `00624bf0`).
pub fn start_game_objects(e: &mut Engine) {
    e.call(0x0084_7480, &[]);
}

/// The static initializers nv-rs runs its own code for. Entry `00fb66a0`
/// constructs the `MemoryManager` (Xbox PDB) singleton at `011f6238`
/// (`00aa3880`): its fields, a memory check, `MemoryManager::Initialize`,
/// the Ni allocator set-up `00866690` and `00aa58d0`. The memory manager is
/// platform (the engine's heap, `Mem`), so in its place, at the same point of
/// the table, runs the allocator set-up of `00866690` ([`start_allocator`]),
/// which the settings' maps need (`00aa1070` allocates through `011f6080`).
pub const STAND_INS: [engine::static_init::StandIn; 1] = [(0x00fb_66a0, start_allocator)];

/// The Ni allocator set-up of `00866690` (called by the memory manager's
/// constructor, `00aa3880`), as the engine's probes and the opt-in
/// interpreter (`crates/engine/tests/real_scda.rs`) run it: `operator new` (`00401000`) of the holder (8 bytes) and of a
/// `BSNiAllocator` (Xbox PDB, 4 bytes) that `00aa2230` gives its vtable,
/// the holder made by `00aa21d0` (allocator stored, byte +4 cleared) and
/// stored at `011f6118`, then `00aa2020`, which resolves that allocator and
/// calls its `Initialize` (slot +0x1c). (`00866690` ends with a call to a
/// library singleton's slot +4 that is not reproduced.)
pub fn start_allocator(e: &mut Engine) {
    // `00aa3880` on the memory manager (`011f6238`), the parts that are game objects and not the
    // heaps: `kThreadScrapHeapMap` (+0x114: `00aa47e0(map, 0x25)`, then its vtable `010a25f8`),
    // which `MemoryManager::GetThreadScrapHeap` (`00aa42e0`) looks the threads up in.
    e.call(0x00aa_47e0, &[0x011f_6238 + 0x114, 0x25]);
    e.mem.set_u32(0x011f_6238 + 0x114, 0x010a_25f8);
    // `00866690`: `operator new(8)` for the holder, `operator new(4)` for the
    // allocator and its constructor `00aa2230`, the holder's constructor
    // `00aa21d0`, the store at `011f6118`, then `00aa2020`. (Its null checks
    // after each `operator new` never fail on the engine's heap.)
    let holder = e.call(0x0040_1000, &[8]).u32();
    let allocator = e.call(0x0040_1000, &[4]).u32();
    let allocator = e.call(0x00aa_2230, &[allocator]).u32();
    let holder = e.call(0x00aa_21d0, &[holder, allocator]).u32();
    e.mem.set_u32(0x011f_6118, holder);
    e.call(0x00aa_2020, &[]);
    // Not reproduced: `00866690`'s last call, slot +4 of the singleton
    // `00af2640` answers with (0, 0, 0), and the heap set-up of `00aa3880` (the
    // memory manager's heaps are platform).
    // `00aa3880`'s last step: the scrap-heap manager (`00aa58d0`).
    e.call(0x00aa_58d0, &[]);
}

/// What a run's sound does ([`sound_choice`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum SoundChoice {
    /// No output asked for (`NV_SOUND` unset or another value): silent.
    None,
    /// Output asked for under a hidden window, nothing recorded: silent, said once.
    Off,
    /// Output: on the device's own pace or the game's clock; muted, the device is fed silence
    /// (a hidden window's recording).
    Out { device_paced: bool, muted: bool },
}

/// The sound of a run with `NV_SOUND` = `sound`, `record` (`NV_SOUND_RECORD` set) and `hidden`
/// (`NV_D3D9_HIDDEN=1`): `out` or `device` is output, but never on the speakers under a hidden
/// window, which is always a test's (the maintainer heard a hidden test's menu music, 2026-11-11):
/// there it is off, or with a recording muted (the mix still made and written to the file).
fn sound_choice(sound: Option<&str>, record: bool, hidden: bool) -> SoundChoice {
    let device_paced = match sound {
        Some("out") => false,
        Some("device") => true,
        _ => return SoundChoice::None,
    };
    if hidden && !record {
        return SoundChoice::Off;
    }
    SoundChoice::Out {
        device_paced,
        muted: hidden,
    }
}

/// The new lighting, once the renderer is chosen (`backends`, `engine_platform::d3d9real::backends`):
/// the ambient occlusion (`fixes::Choice::ambient_occlusion`: `NV_AO`; else, in a launcher's play
/// run, Fallout.ini's `[nv-rs Display] bAmbientOcclusion`; off by default) at its strength
/// (`fAmbientOcclusionStrength`, `NV_AO_STRENGTH`), and the sun shadows
/// (`fixes::Choice::sun_shadows`: `NV_SUN_SHADOWS`; else `bSunShadows`; off by default), characters
/// casting too (`bSunShadowsCharacters`, on by default, in place of the game's own actor shadows).
///
/// Where wgpu alone draws (Vulkan, `NV_D3D9` naming wgpu or the play default) the player can switch
/// them while playing (Shift+F11, `engine_platform::d3d9real::want_lighting_switch`): the choice is
/// the start, and both are installed whatever it is; a frame with both off records nothing for
/// them, so it is what it was. The sun light from the sky's discs (`bSunLightFromSky`, on by
/// default; [`light_from_sky_wanted`]) turns the game's sun light to come from the sun disc by day
/// and the moon by night while the sun shadows draw (`sun_shadows_drawn`, asked each frame: the
/// shadows on and wgpu still drawing, false once the real Direct3D 9 took over at the device's
/// making), so the lit sides, the game's actor shadows and the sun shadows agree with the sky.
///
/// Anywhere else (the real Direct3D 9, which draws neither, or no backend: a test or script) they
/// are as the choice says from the start, and installed only when on: off, nothing is installed,
/// read or recorded, and the game's light is the exe's.
fn want_new_lighting(
    engine: &mut Engine,
    choice: &fixes::Choice,
    backends: Option<engine_platform::d3d9real::Backends>,
) {
    use engine_platform::d3d9real as real;
    // Set before the device is made.
    d3d9_wgpu::sun_shadow::enable_characters(choice.sun_shadow_characters);
    if backends == Some(real::Backends::Wgpu) {
        let start = d3d9_wgpu::scene_light::Parts {
            ambient_occlusion: choice.ambient_occlusion,
            sun_shadows: choice.sun_shadows,
        };
        real::want_lighting_switch(
            scene_light::read_now,
            start,
            choice.ambient_occlusion_strength,
        );
        eprintln!(
            "nv-rs: new lighting: ambient occlusion {} (strength {}), sun shadows {} (characters cast: {}); Shift+F11 switches them in the game",
            if start.ambient_occlusion { "on" } else { "off" },
            choice.ambient_occlusion_strength,
            if start.sun_shadows { "on" } else { "off" },
            choice.sun_shadow_characters,
        );
        if light_from_sky_wanted(choice, backends) {
            engine::sky_sun::want_light_from_sky(engine, real::sun_shadows_drawn);
            eprintln!("nv-rs: the sun light comes from the sun and moon discs while the sun shadows are on (bSunLightFromSky)");
        }
        return;
    }
    // One reader for both: with the sun shadows on, the sun is the sun light the lit shaders take;
    // off, the sun disc's place, as before.
    let reader: fn(&engine_platform::Engine) -> Option<real::SceneView> = if choice.sun_shadows {
        scene_light::read_lit
    } else {
        scene_light::read
    };
    if choice.ambient_occlusion {
        real::want_scene_light(reader, choice.ambient_occlusion_strength);
        eprintln!(
            "nv-rs: new lighting on (ambient occlusion at strength {}; Vulkan only)",
            choice.ambient_occlusion_strength
        );
    }
    if choice.sun_shadows {
        real::want_sun_shadows(reader);
        eprintln!("nv-rs: sun shadows on (Vulkan only; in the game's lighting, or the engineers' overlay with NV_SUN_SHADOWS=debug); characters cast: {} (bSunShadowsCharacters)", choice.sun_shadow_characters);
    }
}

/// Whether the sun light from the sky's discs is installed (`sun::LightFromSky`): `bSunLightFromSky`
/// is on (`fixes::Choice::sun_light_from_sky`) and wgpu alone is asked to draw (`backends`,
/// `engine_platform::d3d9real::backends`), where the sun shadows can be on (from the start or by the
/// player's switch); the light then turns only while they draw ([`want_new_lighting`]). Anything
/// else: the exe's light.
fn light_from_sky_wanted(
    choice: &fixes::Choice,
    backends: Option<engine_platform::d3d9real::Backends>,
) -> bool {
    choice.sun_light_from_sky && backends == Some(engine_platform::d3d9real::Backends::Wgpu)
}

/// Windows' pointer speed for the game's registry read, into `slot` (the kernel's
/// `pointer_speed`): what `read` (the platform's read, `engine_platform::window::pointer_speed`)
/// answers, with its log line, in a run that is not repeatable; in a repeatable one (a test, the
/// same on every machine) nothing is read and the game gets Windows' default 10.
fn take_pointer_speed(
    slot: &mut Option<engine_platform::PointerSpeed>,
    repeatable: bool,
    read: impl FnOnce() -> (Option<engine_platform::PointerSpeed>, String),
) -> Option<String> {
    if repeatable {
        return None;
    }
    let (speed, line) = read();
    *slot = speed;
    Some(line)
}

/// Whether a run takes the system's own pads: every run but a repeatable one (a test route, the
/// same on every machine), which a pad plugged into the machine must not change.
fn system_pads_wanted(repeatable: bool) -> bool {
    !repeatable
}

/// The system's pads behind the game's XInput, put in by `open` (the platform's,
/// `engine_platform::xinput::use_system_pads`), with its log line, when the run wants them
/// ([`system_pads_wanted`]); a repeatable run opens nothing and every user stays "not connected".
fn take_pads(
    engine: &mut Engine,
    repeatable: bool,
    open: impl FnOnce(&mut Engine) -> String,
) -> Option<String> {
    system_pads_wanted(repeatable).then(|| open(engine))
}

#[cfg(test)]
mod tests {
    /// The system's pads (review of #781): a play run puts the opened source behind the game's
    /// XInput, so it answers for user 0; a repeatable run never opens it and every user is "not
    /// connected", whatever pad is plugged in.
    #[test]
    fn a_play_run_takes_the_systems_pads_and_a_repeatable_run_none() {
        use engine_platform::xinput::{self, PadSource};
        /// One pad as user 0.
        struct One;
        impl PadSource for One {
            fn get_state(&mut self, user: u32, state: &mut [u8; 16]) -> u32 {
                if user == 0 {
                    *state = [7; 16];
                    xinput::ERROR_SUCCESS
                } else {
                    xinput::ERROR_DEVICE_NOT_CONNECTED
                }
            }
            fn set_state(&mut self, _: u32, _: &[u8; 4]) -> u32 {
                xinput::ERROR_SUCCESS
            }
        }
        assert!(super::system_pads_wanted(false));
        assert!(!super::system_pads_wanted(true));
        for repeatable in [false, true] {
            let mut e = engine::Engine::new();
            let state = e.mem.alloc(16);
            let mut opened = false;
            let line = super::take_pads(&mut e, repeatable, |e| {
                opened = true;
                xinput::set_source(e, Some(Box::new(One)));
                "pads".to_string()
            });
            assert_eq!(opened, !repeatable);
            assert_eq!(line.is_some(), !repeatable);
            for user in 0..xinput::USERS {
                let want = if user == 0 && !repeatable {
                    xinput::ERROR_SUCCESS
                } else {
                    xinput::ERROR_DEVICE_NOT_CONNECTED
                };
                let answer = xinput::xinput_get_state(&mut e, user, engine::Ptr::new(state));
                assert_eq!(answer, want, "repeatable {repeatable}, user {user}");
            }
        }
    }

    /// A play run (not repeatable) takes the platform's read of the pointer speed into the
    /// kernel, with its line; a repeatable run reads nothing and keeps Windows' default.
    #[test]
    fn a_play_run_takes_the_players_pointer_speed() {
        use engine_platform::PointerSpeed;
        let four = || PointerSpeed::Value {
            kind: 1,
            data: b"4\0".to_vec(),
        };
        let mut slot = None;
        let line = super::take_pointer_speed(&mut slot, false, || (Some(four()), "line".into()));
        assert_eq!(slot, Some(four()));
        assert_eq!(line.as_deref(), Some("line"));
        let mut slot = None;
        let line =
            super::take_pointer_speed(&mut slot, true, || panic!("read in a repeatable run"));
        assert_eq!((slot, line), (None, None));
        let mut slot = None;
        let missing = || (Some(PointerSpeed::Missing(2)), "not set".into());
        super::take_pointer_speed(&mut slot, false, missing);
        assert_eq!(slot, Some(PointerSpeed::Missing(2)));
    }

    /// The light from the sky is installed only with the key on and wgpu alone drawing, whether
    /// the sun shadows start on or not (the player can switch them on; the light turns only while
    /// they draw): with the key off, the real Direct3D 9, both, or no backend, nothing is installed
    /// and the game's light is the exe's.
    #[test]
    fn the_light_from_the_sky_is_installed_only_on_wgpu() {
        use engine_platform::d3d9real::Backends;
        let wgpu = Some(Backends::Wgpu);
        let mut choice = super::fixes::Choice::vanilla();
        assert!(choice.sun_light_from_sky && !choice.sun_shadows);
        assert!(super::light_from_sky_wanted(&choice, wgpu), "switchable");
        choice.sun_shadows = true;
        assert!(super::light_from_sky_wanted(&choice, wgpu));
        for other in [Some(Backends::Real), Some(Backends::RealAndWgpu), None] {
            assert!(!super::light_from_sky_wanted(&choice, other), "{other:?}");
        }
        choice.sun_light_from_sky = false;
        assert!(!super::light_from_sky_wanted(&choice, wgpu));
    }

    /// Off Windows the start goes on on x86-64 (Linux, macOS) and on Apple silicon (aarch64 on
    /// macOS); another processor or ARM Linux is refused, naming both. A start on a processor
    /// other than x86-64 says that the maths differs from a PC's in the last bits.
    #[test]
    fn a_start_off_windows_goes_on_for_x86_64_and_apple_silicon_only() {
        assert_eq!(super::not_provided_on("x86_64", "linux"), Ok(()));
        assert_eq!(super::not_provided_on("x86_64", "macos"), Ok(()));
        assert_eq!(super::not_provided_on("aarch64", "macos"), Ok(()));
        for (arch, os) in [
            ("aarch64", "linux"),
            ("riscv64", "linux"),
            ("powerpc64", "linux"),
            ("x86", "linux"),
            ("arm", "linux"),
        ] {
            let why = super::not_provided_on(arch, os).unwrap_err();
            assert!(why.starts_with(super::REFUSAL_START), "{why}");
            assert!(why.contains(&format!("({arch}, {os})")), "{why}");
            // Nothing that is provided now is named as missing.
            for gone in [
                "x87",
                "RSQRTSS",
                "window",
                "main thread",
                "tables",
                "code page",
            ] {
                assert!(!why.contains(gone), "{gone}: {why}");
            }
        }
        assert_eq!(
            super::not_provided_here(),
            super::not_provided_on(std::env::consts::ARCH, std::env::consts::OS)
        );
        assert_eq!(super::first_starts(true), super::FIRST_STARTS);
        let arm = super::first_starts(false);
        assert!(arm.starts_with(super::FIRST_STARTS), "{arm}");
        assert!(
            arm.contains("builds and passes unit tests on Apple silicon"),
            "{arm}"
        );
        assert!(
            arm.contains("maths differs from a PC's in the last bits in a few functions"),
            "{arm}"
        );
        assert!(arm.contains("never started with the game"), "{arm}");
    }

    /// A scratch installation whose FalloutNV.exe is two bytes (enough to be found).
    #[cfg(not(windows))]
    fn scratch_installation(tag: &str) -> std::path::PathBuf {
        let dir = std::env::temp_dir().join(format!("nv-host-{tag}-{}", std::process::id()));
        std::fs::create_dir_all(dir.join("Data")).unwrap();
        std::fs::write(dir.join("FalloutNV.exe"), b"MZ").unwrap();
        dir
    }

    /// The refusal is made before the exe is mapped, after its version is checked (review of #631,
    /// round 5): a start with a file that is not FalloutNV.exe 1.4.0.525 says so (status 1, a
    /// report asked), not the expected stop; with the right exe (a check that passes) it stops
    /// with the refusal.
    #[cfg(not(windows))]
    #[test]
    fn a_start_off_windows_checks_the_version_then_stops_with_the_refusal() {
        let dir = scratch_installation("refusal");
        let err = super::Host::start(&dir.join("Data")).err().unwrap();
        assert_ne!(Some(err.clone()), super::not_provided_here().err());
        assert!(err.contains("1.4.0.525"), "{err}");
        assert_eq!(super::error_status(&err), 1);
        let exe = dir.join("FalloutNV.exe");
        assert_eq!(
            super::stop_off_windows(&exe, &|_| Ok(())),
            super::not_provided_here()
        );
        assert_eq!(
            super::stop_off_windows(&exe, &|_| Err("another build".into())),
            Err("another build".to_string())
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// Review of #631 (round 2): `nv-viewer --check` off Windows checks the exe's version FIRST
    /// (a file that is not FalloutNV.exe 1.4.0.525 is said as such, status 1), and only then
    /// stops as the start does; with no exe it says that.
    #[cfg(not(windows))]
    #[test]
    fn the_installation_check_off_windows_checks_the_version_first() {
        let dir = scratch_installation("check");
        let err = super::check_installation(&dir.join("Data")).unwrap_err();
        assert_ne!(Some(err.clone()), super::not_provided_here().err());
        assert!(err.contains("1.4.0.525"), "{err}");
        assert_eq!(super::error_status(&err), 1);
        let _ = std::fs::remove_dir_all(&dir);
        let missing = super::check_installation(&dir.join("Data")).unwrap_err();
        assert!(missing.ends_with("FalloutNV.exe: not found"), "{missing}");
    }

    /// The order of the start off Windows (review of #681): the settings' reading (which finds
    /// `Fallout.ini` through the Documents folder) comes before the run's renderer choice, and must
    /// not fix the choice to "draws nothing". Run in a child process of its own, as the choice is
    /// the process's.
    #[cfg(not(windows))]
    #[test]
    fn the_settings_reading_leaves_the_renderer_choice_to_the_start() {
        const CHILD: &str = "NV_HOST_TEST_CHOICE_CHILD";
        if std::env::var_os(CHILD).is_some() {
            let _ = crate::fixes::Choice::read_with(false);
            assert!(crate::game_ini::path().is_some());
            engine_platform::d3d9real::want_backend(engine_platform::d3d9real::Backends::Wgpu);
            assert!(engine_platform::d3d9real::wanted());
            return;
        }
        let out = std::process::Command::new(std::env::current_exe().unwrap())
            .args([
                "--exact",
                "tests::the_settings_reading_leaves_the_renderer_choice_to_the_start",
                "--nocapture",
            ])
            .env(CHILD, "1")
            .env_remove("NV_D3D9")
            .env_remove("NV_D3D9_ADAPTER")
            .env("HOME", std::env::temp_dir())
            .env_remove("XDG_DATA_HOME")
            .output()
            .unwrap();
        let text = String::from_utf8_lossy(&out.stdout).to_string()
            + &String::from_utf8_lossy(&out.stderr);
        assert!(out.status.success(), "{text}");
        assert!(text.contains("1 passed"), "{text}");
        // The machine's part was not made by the settings' reading: no window system or card
        // was asked there (those lines come only from the start's display part).
        assert!(!text.contains("machine table: no display"), "{text}");
    }

    /// Review of #631 (round 2): the start's expected stop off Windows ends with a status of its
    /// own (play.sh says it needs no report); any other error with 1.
    #[cfg(not(windows))]
    #[test]
    fn the_expected_stop_off_windows_has_its_own_status() {
        let dir = scratch_installation("status");
        // The right exe (a version check that passes), as the start makes the stop: where a stop
        // is left (a processor other than x86-64 and Apple silicon) it has its own status; elsewhere the start
        // goes on.
        let stop = super::stop_off_windows(&dir.join("FalloutNV.exe"), &|_| Ok(()));
        let _ = std::fs::remove_dir_all(&dir);
        match stop {
            Err(err) => assert_eq!(super::error_status(&err), super::NOT_PROVIDED_STATUS),
            Ok(()) => {
                // Held in a binding: a `cfg!` asserted directly is a constant to clippy where it
                // is true (macOS on Apple silicon: `assertions_on_constants`).
                let provided = cfg!(any(
                    target_arch = "x86_64",
                    all(target_arch = "aarch64", target_os = "macos")
                ));
                assert!(provided, "the start went on where nothing is built");
            }
        }
        assert_eq!(super::NOT_PROVIDED_STATUS, 69);
        assert_eq!(super::error_status("FalloutNV.exe: not found"), 1);
    }

    /// Every refusal (a processor other than x86-64 and Apple silicon, ARM Linux included) has the
    /// expected stop's status; any other error 1.
    #[test]
    fn every_refusal_has_the_expected_stops_status() {
        for (arch, os) in [("riscv64", "linux"), ("aarch64", "linux")] {
            let why = super::not_provided_on(arch, os).unwrap_err();
            assert_eq!(
                super::error_status(&why),
                super::NOT_PROVIDED_STATUS,
                "{why}"
            );
        }
        assert_eq!(super::NOT_PROVIDED_STATUS, 69);
        assert_eq!(super::error_status("FalloutNV.exe: not found"), 1);
        assert_eq!(
            super::error_status("NV_CODE_PAGE=932: give 1252 (English, ...)"),
            1
        );
        assert!(!super::FIRST_STARTS.starts_with(super::REFUSAL_START));
    }

    /// The display part of the machine table is made only after the renderer choice: before it,
    /// an error naming the order, never a table that silently says the run draws nothing.
    #[test]
    fn the_display_part_waits_for_the_renderer_choice() {
        let why = super::renderer_chosen_first(false).unwrap_err();
        assert!(why.contains("before the run chose its renderer"), "{why}");
        assert_eq!(super::renderer_chosen_first(true), Ok(()));
    }

    #[test]
    fn a_hidden_window_never_plays_on_the_speakers() {
        use super::{sound_choice, SoundChoice};
        let out = |device_paced, muted| SoundChoice::Out {
            device_paced,
            muted,
        };
        assert_eq!(sound_choice(None, false, false), SoundChoice::None);
        assert_eq!(sound_choice(Some("other"), true, true), SoundChoice::None);
        assert_eq!(sound_choice(Some("out"), false, false), out(false, false));
        assert_eq!(sound_choice(Some("device"), true, false), out(true, false));
        assert_eq!(sound_choice(Some("out"), false, true), SoundChoice::Off);
        assert_eq!(sound_choice(Some("device"), false, true), SoundChoice::Off);
        assert_eq!(sound_choice(Some("out"), true, true), out(false, true));
    }

    use super::*;

    /// `NiInit` runs when translated, through the miss recorder: a stop is
    /// kept (with its misses under `niinit`) and start-up goes on.
    #[test]
    fn ni_init_runs_through_the_recorder_or_says_why_not() {
        let mut e = Engine::new();
        let mut movement = player_move::PlayerMovement::default();
        e.register(0x00aa_20b0, |e, a| {
            assert_eq!(a, [0]);
            e.call(0x00ab_cdef, &[])
        });
        let why = start_ni(&mut e, &mut movement).expect("stopped");
        assert!(why.starts_with("open function 00abcdef"), "{why}");
        assert_eq!(movement.misses[&0x00ab_cdef].stage, "niinit");
        e.register(0x00aa_20b0, |_, _| engine::Ret::default());
        assert_eq!(start_ni(&mut e, &mut movement), None);
    }

    /// `__cinit`'s head calls `_fpmath(1)` through `_FPinit` and then encodes the table.
    #[test]
    fn the_cinit_float_set_up_runs_fpmath_then_encodes_the_table() {
        let mut e = Engine::new();
        let mut movement = player_move::PlayerMovement::default();
        e.mem.map(0x010f_1000, 0x1000);
        e.mem.set_u32(FP_INIT, 0x00ec_5f4d);
        let calls = std::rc::Rc::new(std::cell::RefCell::new(Vec::new()));
        let log = calls.clone();
        e.register_double(0x00ec_5f4d, move |_, a| {
            log.borrow_mut().push((0x00ec_5f4d, a.to_vec()));
            engine::Ret::default()
        });
        let log = calls.clone();
        e.register_double(INITP_MISC_CFLTCVT_TAB, move |_, a| {
            log.borrow_mut().push((INITP_MISC_CFLTCVT_TAB, a.to_vec()));
            engine::Ret::default()
        });
        start_cinit_float(&mut e, &mut movement);
        assert_eq!(
            *calls.borrow(),
            vec![(0x00ec_5f4d, vec![1]), (INITP_MISC_CFLTCVT_TAB, vec![])]
        );
        assert!(movement.misses.is_empty());
    }

    /// After the renderer's start-up point the main thread computes at 24-bit
    /// precision (0x007F), as measured in the game.
    #[test]
    fn the_renderer_start_up_sets_24_bit_precision_on_the_main_thread() {
        let mut e = Engine::new();
        assert_eq!(engine::x87::control_word(), 0x027f);
        start_renderer_fpu(&mut e);
        assert_eq!(engine::units::crt::x87_control_word(&mut e), 0x007f);
        assert_eq!(engine::x87::x87_div(1.0, 3.0), f64::from(1.0f32 / 3.0));
    }

    #[test]
    fn an_installation_without_the_executable_is_refused_by_path() {
        let data = std::env::temp_dir()
            .join("nv-rs-host-test-no-game")
            .join("Data");
        let err = match Host::start(&data) {
            Ok(_) => panic!("started without an executable"),
            Err(err) => err,
        };
        assert!(err.contains("FalloutNV.exe: not found"), "{err}");
        assert!(err.contains("1.4.0.525"), "{err}");
    }

    /// With `NV_EXE` set to an installed FalloutNV.exe 1.4.0.525: the game
    /// code starts on its folder, the allocator holder is in place and
    /// `operator new` hands out memory.
    #[test]
    fn starts_on_the_installed_executable_when_given() {
        let Some(path) = std::env::var("NV_EXE").ok().filter(|p| !p.is_empty()) else {
            return;
        };
        let exe = PathBuf::from(path);
        let data = exe.parent().unwrap().join("Data");
        let mut host = Host::start(&data).unwrap();
        assert_eq!(host.exe, exe);
        assert_ne!(host.engine.mem.u32(0x011f_6118), 0);
        let block = host.engine.call(0x0040_1000, &[0x20]).u32();
        assert_ne!(block, 0);
        assert!(host.describe().contains("1.4.0.525"));
    }
}
