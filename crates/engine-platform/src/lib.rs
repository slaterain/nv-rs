//! The platform layer of the engine (ADR-0006, docs/ENGINE_CRATE.md): the Windows imports the
//! game calls and the objects behind them, replaced by Rust (docs/ENGINE_PORT_PLAN.md,
//! "platform"). Hand-written, owned by the lead.
//!
//! The window, Direct3D 9 and D3DX (modelled, and forwarded to the real `d3d9.dll` with
//! `NV_D3D9=real`), DirectInput, DirectSound with its mixer and resampler, DirectShow, Bink,
//! Ogg Vorbis, `mmio`, files, `LoadLibraryA`, the process side and NVAPI. Its core, the kernel
//! objects, threads, `VirtualAlloc`, the memory manager, the clock and the loader's module
//! handles and fiber-local storage, stays in `engine-core`
//! (`units/platform.rs`), which the engine part crates' tests need; this crate is the rest, which
//! only the `engine` facade and the host depend on, so a change here rebuilds no part crate.
//!
//! It joins the core through `engine_core::units::platform::Layer` ([`LAYER`]): its imports
//! come after the core's in `imports`, its [`State`] is each engine's `Kernel::platform`, and
//! `CloseHandle` on one of its file handles runs [`files::closed`], and `GetProcAddress` on a module
//! it loaded asks [`library::proc_address`]. [`units::funcs`] (which
//! `Engine::new` runs in a program that links this crate) installs it.
//!
//! The files were `engine-core`'s `units/platform/` folder; the core's items are re-exported
//! here, so `super::<item>` and `crate::<module>` reach them as before.

// The same lints as `engine-core` allows, for the same reasons (see its `lib.rs`).
#![allow(clippy::doc_lazy_continuation)]
#![allow(clippy::neg_cmp_op_on_partial_ord)]
#![allow(clippy::too_many_arguments)]
#![allow(clippy::only_used_in_recursion)]
#![allow(clippy::needless_range_loop)]
#![allow(clippy::neg_multiply)]
#![allow(clippy::collapsible_match)]
#![allow(clippy::manual_saturating_arithmetic)]
#![allow(clippy::eq_op)]
#![allow(clippy::needless_late_init)]
#![allow(clippy::assign_op_pattern)]
#![cfg_attr(test, allow(clippy::type_complexity))]
#![cfg_attr(test, allow(clippy::useless_vec))]

#[allow(unused_imports)]
use crate::prelude::*;

// The core's model and the core of the platform layer, as the files reached them in `engine-core`.
/// The drawing side's hitch counts (`d3d9_stream::hitch`), for the host's hitch log.
pub use d3d9_stream::hitch as stream_hitch;
pub use engine_core::units::platform::*;
pub use engine_core::{abi, exe, mem, prelude, ptr, queue_check, sse, thread_host, types, x87};
pub use engine_core::{args, entry, layout};
pub use engine_core::{AbiFn, Engine, Field, Inline, Layout, Mem, Ptr, Ret, Scalar};

/// This layer's [`State`] in the engine `$e` (`&mut`): `state!(e).sound`, as `e.kernel.sound`
/// was. It borrows only `$e.kernel.platform`, so the engine's other fields stay free.
macro_rules! state {
    ($e:expr) => {
        $crate::state_mut(&mut $e.kernel.platform)
    };
}

/// [`state!`] to read, where `$e` is `&Engine` or something else in it is borrowed beside it.
macro_rules! state_ref {
    ($e:expr) => {
        $crate::state(&$e.kernel.platform)
    };
}

/// The Direct3D 9 device's state ([`d3d9::DeviceState`]) in the engine `$e` (`&mut`), apart from
/// the kernel (`Engine::device`): under the device lock with real threads (the device's own
/// functions, or `real_threads::device_guard` in a kernel-locked one), checked in debug builds.
/// It borrows only `$e.device`.
macro_rules! device {
    ($e:expr) => {{
        let held = $crate::device_held(&$e);
        $crate::device_mut(&mut $e.device, held)
    }};
}

/// [`device!`] to read, where `$e` is `&Engine` or something else in it is borrowed beside it.
macro_rules! device_ref {
    ($e:expr) => {{
        let held = $crate::device_held(&$e);
        $crate::device(&$e.device, held)
    }};
}

#[cfg(test)]
pub(crate) mod alloc_count;
pub mod bink;
pub mod code_page;
#[cfg(test)]
mod crt_stdio_tests;
pub mod d3d9;
#[cfg(windows)]
pub mod d3d9backend;
pub mod d3d9device;
pub mod d3d9draw;
mod d3d9items;
pub mod d3d9query;
pub mod d3d9real;
pub mod d3d9resource;
pub mod d3dx;
#[cfg(windows)]
pub mod d3dxreal;
pub mod dinput;
pub use ds_mix::ds3d;
pub use ds_mix::dsfx;
pub mod dshow;
pub mod dsound;
pub mod files;
pub mod host_paths;
pub mod ini;
pub mod library;
pub mod machine_table;
pub use ds_mix::mixer;
pub mod mmio;
pub mod mod_files;
pub mod nls;
pub mod nvapi;
pub mod process;
pub use ds_mix::resampler;
pub use ds_mix::sound_out;
pub use ds_mix::speakers;
pub mod time;
pub mod vorbisfile;
pub mod window;
pub mod winsock;
pub mod xinput;
pub mod zone;

/// This layer's state in each engine (`Kernel::platform`; made by [`LAYER`]'s `new_state`).
#[derive(Debug, Default)]
pub struct State {
    /// The DirectInput 8 objects and the keyboard and mouse state behind them ([`dinput`]).
    pub input: dinput::Input,
    /// The DirectSound 8 objects ([`dsound`]).
    pub sound: dsound::Sound,
    /// The machine table, NvAPI's and D3DX's state ([`d3d9::Graphics`]); the Direct3D 9 device and
    /// its objects are apart, outside the kernel ([`d3d9::DeviceState`], [`device!`]).
    pub graphics: d3d9::Graphics,
    /// Window classes, windows, the message queue and the command line ([`window`]).
    pub windows: window::Windows,
    /// The files the game made in this run ([`files`]).
    pub disk: files::Disk,
    /// The process side: the ANSI command line and the environment blocks ([`process`]).
    pub process: process::Process,
    /// Mods' own files and the port's folder that keeps them ([`mod_files`]).
    pub mod_files: mod_files::ModFiles,
    /// The pads behind the game's XInput ([`xinput`]): none until the host puts the system's in.
    pub pads: xinput::Pads,
}

/// What runs before the platform layer ends the process itself, which it does in one place: the
/// game's window closed (its X button, Alt-F4: `d3d9real`'s window procedure, `WM_CLOSE`). The
/// host registers the copy-out of saves' flush here (`host::save_out`), so a save handed to its
/// thread just before is on disk when the process ends. Every other end of a run goes through
/// the host's own end of main's frames, which flushes too.
static EXIT_HOOKS: std::sync::Mutex<Vec<fn()>> = std::sync::Mutex::new(Vec::new());

/// The hooks that run after every [`on_exit`] one ([`on_exit_late`]): the port's own files that
/// can be made again (the wgpu backend's pipeline cache and list, about 5 MB), so the player's
/// save is on disk before them, whichever was registered first.
static LATE_EXIT_HOOKS: std::sync::Mutex<Vec<fn()>> = std::sync::Mutex::new(Vec::new());

/// Registers `hook` to run before the platform layer ends the process ([`EXIT_HOOKS`]).
pub fn on_exit(hook: fn()) {
    EXIT_HOOKS
        .lock()
        .unwrap_or_else(|p| p.into_inner())
        .push(hook);
}

/// Registers `hook` to run before the process ends, after every [`on_exit`] hook
/// ([`LATE_EXIT_HOOKS`]).
pub fn on_exit_late(hook: fn()) {
    LATE_EXIT_HOOKS
        .lock()
        .unwrap_or_else(|p| p.into_inner())
        .push(hook);
}

/// What [`end_process`] runs first, at every end of the process (the exit hooks run only where the platform layer ends
/// it itself): the host's log writers' flush (`host::hitch_log`), so the lines still on their way to the log are
/// written before anything else ends.
static END_HOOKS: std::sync::Mutex<Vec<fn()>> = std::sync::Mutex::new(Vec::new());

/// The line that said how the run ends (the game's stop or return, the window's close), which
/// [`end_process`] says again as the log's last line once the render thread has stopped: its
/// teardown prints after it ([`end_line`]).
static END_LINE: std::sync::Mutex<Option<String>> = std::sync::Mutex::new(None);

/// Keeps `line`, just printed as the run's last, for [`end_process`] to say again at the very end.
pub fn end_line(line: &str) {
    *END_LINE.lock().unwrap_or_else(|p| p.into_inner()) = Some(line.to_owned());
}

/// Registers `hook` to run first in [`end_process`] ([`END_HOOKS`]).
pub fn on_end(hook: fn()) {
    END_HOOKS
        .lock()
        .unwrap_or_else(|p| p.into_inner())
        .push(hook);
}

/// Runs the hooks [`on_end`] registered, in order ([`end_process`] does, first; tests call it).
pub fn run_end_hooks() {
    let hooks = END_HOOKS.lock().unwrap_or_else(|p| p.into_inner()).clone();
    for hook in hooks {
        hook();
    }
}

/// Runs the hooks [`on_exit`] registered, in order, then those [`on_exit_late`] registered (the
/// platform layer is ending the process).
pub fn run_exit_hooks() {
    // (Not in this crate's tests, whose exit-hook test runs beside the drawing helper's: that
    // test calls `finish_drawing_at_exit` itself.)
    #[cfg(not(test))]
    finish_drawing_at_exit(DRAW_EXIT_LIMIT);
    let hooks = EXIT_HOOKS.lock().unwrap_or_else(|p| p.into_inner()).clone();
    let late = LATE_EXIT_HOOKS
        .lock()
        .unwrap_or_else(|p| p.into_inner())
        .clone();
    for hook in hooks.into_iter().chain(late) {
        hook();
    }
}

/// How long the end of the process waits for a drawing job still running
/// ([`finish_drawing_at_exit`]).
const DRAW_EXIT_LIMIT: std::time::Duration = std::time::Duration::from_secs(2);

/// At the end of the process (before the exit hooks, and again in [`end_process`] for the ends
/// that skip them: the game's `ExitProcess` and a stop reach the host's end of main, the window's
/// close comes from its own thread): the drawing thread's job, if one is posted, is finished
/// before the device and the command stream go, waiting at most `limit`
/// (`engine_core::real_threads::finish_draw_at_exit`), so the process never hangs at exit. A
/// second call finds nothing to do.
pub(crate) fn finish_drawing_at_exit(
    limit: std::time::Duration,
) -> engine_core::real_threads::DrawAtExit {
    let found = engine_core::real_threads::finish_draw_at_exit(limit);
    if found == engine_core::real_threads::DrawAtExit::StillRunning {
        eprintln!(
            "NV_DRAW_THREAD: the drawing job was still running at the end ({} ms waited): the run \
             ends without it",
            limit.as_millis()
        );
    }
    found
}

/// At the end of the process, after the drawing job: the render thread (`d3d9_stream::stop_render_at_exit`)
/// stops at the end of the chunk it is carrying out, waiting at most `limit`, so the graphics
/// driver is not inside a Present when the process's exit tears it down (a segfault and a core
/// dump at a game error stop, 2026-12-06). The chunks still queued are not drawn.
fn stop_render_at_exit(limit: std::time::Duration) {
    if d3d9_stream::stop_render_at_exit(limit) == d3d9_stream::RenderStop::StillRunning {
        eprintln!(
            "NV_RENDER_THREAD: the render thread was still running at the end ({} ms waited): the \
             run ends without it",
            limit.as_millis()
        );
    }
}

/// Ends the process with `code`, as `std::process::exit` does, once the profiler's sampler has
/// stopped (`engine_core::profile::stop`; nothing when the profiler is off). Ending a process
/// stops its other threads wherever they are: a sampler stopped between suspending a thread and
/// resuming it left the thread ending the process suspended, and the process never ended
/// (2026-11-11). Every end of a game run goes through here.
///
/// The first caller owns the exit and its status ([`exit_caller`]). A later caller on another
/// thread parks for good: the owner's `exit` ends it too. The owner calling again, as macOS's game
/// thread does when a panic inside this function reaches its `catch_unwind` (`run_on_main_thread`),
/// ends the process at once with the new status: parking there would leave the window's loop
/// keeping the process alive, and what panicked the first time is not run again.
pub fn end_process(code: i32) -> ! {
    static OWNER: std::sync::OnceLock<std::thread::ThreadId> = std::sync::OnceLock::new();
    match exit_caller(&OWNER) {
        ExitCaller::First => {}
        ExitCaller::Owner => std::process::exit(code),
        ExitCaller::Other => loop {
            std::thread::park();
        },
    }
    // The log lines still on their way written first.
    run_end_hooks();
    finish_drawing_at_exit(DRAW_EXIT_LIMIT);
    stop_render_at_exit(DRAW_EXIT_LIMIT);
    if let Some(line) = END_LINE.lock().unwrap_or_else(|p| p.into_inner()).take() {
        eprintln!("{line}");
    }
    // What the start screen's capture still holds reaches the console and the log first.
    d3d9_wgpu::loading::finish_output();
    engine_core::profile::stop();
    std::process::exit(code)
}

/// Who called [`end_process`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ExitCaller {
    /// The first caller: it owns the exit.
    First,
    /// The owner, calling again.
    Owner,
    /// A thread other than the owner, after it.
    Other,
}

/// Who the calling thread is to the exit `owner` holds (the first caller's thread, kept the
/// first time).
fn exit_caller(owner: &std::sync::OnceLock<std::thread::ThreadId>) -> ExitCaller {
    let me = std::thread::current().id();
    let mut first = false;
    let owner = *owner.get_or_init(|| {
        first = true;
        me
    });
    if first {
        ExitCaller::First
    } else if owner == me {
        ExitCaller::Owner
    } else {
        ExitCaller::Other
    }
}

#[cfg(test)]
mod exit_caller_tests {
    use super::*;

    /// The test runs on its own `OnceLock`, as [`end_process`] does on its static one, so nothing
    /// ends the test process: the first caller owns the exit, its second call is the owner's, and
    /// a call from another thread is a later caller's (the one that parks).
    #[test]
    fn the_first_caller_owns_the_exit_and_only_other_threads_park() {
        let owner = std::sync::OnceLock::new();
        assert_eq!(exit_caller(&owner), ExitCaller::First);
        assert_eq!(exit_caller(&owner), ExitCaller::Owner);
        let other = std::thread::scope(|s| s.spawn(|| exit_caller(&owner)).join().unwrap());
        assert_eq!(other, ExitCaller::Other);
        assert_eq!(exit_caller(&owner), ExitCaller::Owner);
    }
}

#[cfg(test)]
mod exit_hook_tests {
    use super::*;

    static ORDER: std::sync::Mutex<Vec<&'static str>> = std::sync::Mutex::new(Vec::new());

    fn cache() {
        ORDER.lock().unwrap().push("cache");
    }

    fn save() {
        ORDER.lock().unwrap().push("save");
    }

    /// A late hook (the wgpu caches) runs after an ordinary one (the saves' flush) even when it
    /// was registered first, as the wgpu cache's is (at the start; the flush at the first save).
    #[test]
    fn the_saves_flush_runs_before_the_caches() {
        on_exit_late(cache);
        on_exit(save);
        run_exit_hooks();
        let order: Vec<_> = ORDER
            .lock()
            .unwrap()
            .iter()
            .copied()
            .filter(|h| matches!(*h, "save" | "cache"))
            .collect();
        assert_eq!(order, ["save", "cache"]);
    }
}

/// The [`State`] in an engine's `Kernel::platform`.
#[inline]
pub fn state(slot: &Option<Box<dyn std::any::Any>>) -> &State {
    let any = slot
        .as_deref()
        .expect("the engine has the platform layer's state");
    debug_assert!(any.is::<State>());
    // SAFETY: only `Engine::new` fills `Kernel::platform`, from the one `LAYER`'s `new_state`,
    // which makes a `State`. This runs on every platform call, so no `TypeId` check in release.
    unsafe { &*(any as *const dyn std::any::Any as *const State) }
}

/// The [`State`] in an engine's `Kernel::platform`, to change.
#[inline]
pub fn state_mut(slot: &mut Option<Box<dyn std::any::Any>>) -> &mut State {
    let any = slot
        .as_deref_mut()
        .expect("the engine has the platform layer's state");
    debug_assert!(any.is::<State>());
    // SAFETY: as in [`state`].
    unsafe { &mut *(any as *mut dyn std::any::Any as *mut State) }
}

fn new_state() -> Box<dyn std::any::Any> {
    Box::<State>::default()
}

/// Whether the Direct3D 9 device's state may be reached now ([`device!`]'s check): this thread
/// holds the device lock, or there are no real threads. Always true in release builds, which don't
/// check.
#[inline]
pub fn device_held(e: &Engine) -> bool {
    !cfg!(debug_assertions) || engine_core::real_threads::device_lock_held(e)
}

/// The [`d3d9::DeviceState`] in an engine's `Engine::device`; `held` is [`device_held`].
#[inline]
pub fn device(slot: &DeviceRef, held: bool) -> &d3d9::DeviceState {
    engine_core::real_threads::note_device_state();
    debug_assert!(held, "the Direct3D 9 state reached without the device lock");
    let any = slot
        .get()
        .expect("the engine has the platform layer's device state");
    debug_assert!(any.is::<d3d9::DeviceState>());
    // SAFETY: only `Engine::new` fills `Engine::device`, from the one `LAYER`'s
    // `new_device_state`, which makes a `DeviceState`. This runs on every Direct3D call, so no
    // `TypeId` check in release.
    unsafe { &*(any as *const dyn std::any::Any as *const d3d9::DeviceState) }
}

/// The [`d3d9::DeviceState`] in an engine's `Engine::device`, to change; `held` is
/// [`device_held`]. Inside a native section (`engine_core::native_draw`) every reach of the state
/// but the section's own sets and draws is a boundary first (DESIGN B.10): the model takes the
/// section's state and the section's packets go into the stream ahead of anything the caller sends
/// (`d3d9device::native_boundary`).
#[inline]
pub fn device_mut(slot: &mut DeviceRef, held: bool) -> &mut d3d9::DeviceState {
    let state = device_raw(slot, held);
    if state.device_objects.native_open {
        d3d9device::native_boundary(state);
    }
    state
}

/// [`device_mut`] without a native section's boundary: the section's own sets and draws
/// (`d3d9device`'s `native`), which keep the model's objects' counts but leave its tables to the
/// next boundary.
#[inline]
pub(crate) fn device_raw(slot: &mut DeviceRef, held: bool) -> &mut d3d9::DeviceState {
    engine_core::real_threads::note_device_state();
    device_unnoted(slot, held)
}

/// [`device_raw`] with no note to the device call recorder
/// (`engine_core::real_threads::note_device_state`): only for the device entry's direct writes into
/// a native section (`d3d9device`'s `native`), which the core makes only while nothing watches this
/// thread's device calls, when that note does nothing.
#[inline(always)]
pub(crate) fn device_unnoted(slot: &mut DeviceRef, held: bool) -> &mut d3d9::DeviceState {
    debug_assert!(held, "the Direct3D 9 state reached without the device lock");
    let any = slot
        .get_mut()
        .expect("the engine has the platform layer's device state");
    debug_assert!(any.is::<d3d9::DeviceState>());
    // SAFETY: as in [`device`].
    unsafe { &mut *(any as *mut dyn std::any::Any as *mut d3d9::DeviceState) }
}

fn new_device_state() -> Box<dyn std::any::Any> {
    Box::<d3d9::DeviceState>::default()
}

/// `CloseHandle` on a file handle: [`files::closed`].
fn file_closed(e: &mut Engine, file: &Opaque) {
    if let Some(file) = file.get::<files::OpenFile>() {
        files::closed(e, file);
    }
}

/// This layer, as the core takes it.
pub static LAYER: Layer = Layer {
    imports: layer_imports,
    new_state,
    new_device_state,
    file_closed,
    proc_address: library::proc_address,
    device_calls: &d3d9::DEVICE_CALLS,
    d3dx: &d3dx::DIRECT,
};

/// This crate's registered functions, as the `engine` facade takes each engine crate's.
pub mod units {
    /// The functions this layer registers at exe addresses; installs the layer for the
    /// engines made from now on (`Engine::new` runs this before it makes the kernel).
    pub fn funcs(out: &mut Vec<(u32, crate::AbiFn)>) {
        crate::install_layer(&crate::LAYER);
        engine_core::mod_files::install(&crate::mod_files::CALLS);
        out.extend(crate::layer_funcs());
    }
}

fn layer_funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00ed_193c, d3d9::cpu_id_flag_test() -> u32),
        entry!(0x00ed_1951, d3d9::cpuid(u32, Ptr)),
        entry!(0x00ed_1964, d3d9::cpuid(u32, Ptr)),
    ]
}

/// (DLL, name, platform version) of this layer's imports with a Rust stand-in; the core's
/// `imports` answers them after its own.
fn layer_imports() -> Vec<(&'static str, &'static str, AbiFn)> {
    // The game's texture making hands a file over before the renderer's lock (`engine_core::texture_ahead`).
    engine_core::texture_ahead::set(d3dx::prepare_texture);
    // A thread's waits for the render thread, noted for the hitch log's naming of a lock's holder.
    d3d9_stream::hitch::set_wait_hook(engine_core::thread_cpu::note_render_wait);
    let k = "KERNEL32.dll";
    #[allow(unused_mut)]
    let mut imports = vec![
        (
            k,
            "GetPrivateProfileStringA",
            entry!(0, ini::get_private_profile_string_a(Ptr, Ptr, Ptr, Ptr, u32, Ptr) -> u32).1,
        ),
        (
            k,
            "WritePrivateProfileStringA",
            entry!(0, ini::write_private_profile_string_a(Ptr, Ptr, Ptr, Ptr) -> u32).1,
        ),
        (
            "USER32.dll",
            "GetAsyncKeyState",
            entry!(0, dinput::get_async_key_state(u32) -> u32).1,
        ),
        // The game imports XInput by ordinal: 2 `XInputGetState`, 3 `XInputSetState`.
        (
            "XINPUT1_3.dll",
            "#2",
            entry!(0, xinput::xinput_get_state(u32, Ptr) -> u32).1,
        ),
        (
            "XINPUT1_3.dll",
            "#3",
            entry!(0, xinput::xinput_set_state(u32, Ptr) -> u32).1,
        ),
        // The game imports Winsock by ordinal, for Havok's Visual Debugger only: the answers of a
        // PC without a network (`winsock`).
        (
            "WSOCK32.dll",
            "#115",
            entry!(0, winsock::wsa_startup(u32, Ptr) -> u32).1,
        ),
        (
            "WSOCK32.dll",
            "#111",
            entry!(0, winsock::wsa_get_last_error() -> u32).1,
        ),
        (
            "WSOCK32.dll",
            "#23",
            entry!(0, winsock::socket(u32, u32, u32) -> u32).1,
        ),
        (
            "WSOCK32.dll",
            "#1",
            entry!(0, winsock::accept(u32, Ptr, Ptr) -> u32).1,
        ),
        (
            "WSOCK32.dll",
            "#3",
            entry!(0, winsock::close_socket(u32) -> u32).1,
        ),
        (
            "WSOCK32.dll",
            "#21",
            entry!(0, winsock::set_socket_option(u32, u32, u32, Ptr, u32) -> u32).1,
        ),
        (
            "WSOCK32.dll",
            "#2",
            entry!(0, winsock::bind(u32, Ptr, u32) -> u32).1,
        ),
        (
            "WSOCK32.dll",
            "#13",
            entry!(0, winsock::listen(u32, u32) -> u32).1,
        ),
        (
            "WSOCK32.dll",
            "#57",
            entry!(0, winsock::get_host_name(Ptr, u32) -> u32).1,
        ),
        (
            "WSOCK32.dll",
            "#18",
            entry!(0, winsock::select(u32, Ptr, Ptr, Ptr, Ptr) -> u32).1,
        ),
        (
            "WSOCK32.dll",
            "#9",
            entry!(0, winsock::host_to_net_short(u32) -> u32).1,
        ),
        (
            "WSOCK32.dll",
            "#15",
            entry!(0, winsock::net_to_host_short(u32) -> u32).1,
        ),
        (
            "USER32.dll",
            "GetSystemMetrics",
            entry!(0, window::get_system_metrics(u32) -> u32).1,
        ),
        (
            "USER32.dll",
            "EnumDisplayDevicesA",
            entry!(0, d3d9::enum_display_devices_a(Ptr, u32, Ptr, u32) -> u32).1,
        ),
        (
            k,
            "LoadLibraryA",
            entry!(0, library::load_library_a(Ptr) -> u32).1,
        ),
        (k, "FreeLibrary", entry!(0, library::free_library(u32) -> u32).1),
        ("d3dx9_38.dll", "D3DXMatrixMultiply", d3dx::DIRECT.matrix_multiply.0),
        ("d3dx9_38.dll", "D3DXMatrixMultiplyTranspose", d3dx::DIRECT.matrix_multiply_transpose.0),
        (
            "d3dx9_38.dll",
            "D3DXMatrixRotationYawPitchRoll",
            entry!(0, d3dx::matrix_rotation_yaw_pitch_roll(Ptr, u32, u32, u32) -> u32).1,
        ),
        ("d3dx9_38.dll", "D3DXMatrixTranspose", d3dx::DIRECT.matrix_transpose.0),
        ("d3dx9_38.dll", "D3DXVec3TransformNormal", d3dx::DIRECT.vec3_transform_normal.0),
        ("d3dx9_38.dll", "D3DXVec3Normalize", d3dx::DIRECT.vec3_normalize.0),
        ("d3dx9_38.dll", "D3DXVec3TransformCoord", d3dx::DIRECT.vec3_transform_coord.0),
        ("d3dx9_38.dll", "D3DXMatrixInverse", d3dx::DIRECT.matrix_inverse.0),
        ("d3dx9_38.dll", "D3DXPlaneNormalize", d3dx::DIRECT.plane_normalize.0),
        ("d3dx9_38.dll", "D3DXPlaneTransform", d3dx::DIRECT.plane_transform.0),
        (
            "d3dx9_38.dll",
            "D3DXVec4Transform",
            entry!(0, d3dx::vec4_transform_import(Ptr, Ptr, Ptr) -> u32).1,
        ),
        (
            "d3dx9_38.dll",
            "D3DXGetImageInfoFromFileInMemory",
            entry!(0, d3dx::get_image_info_from_file_in_memory(Ptr, u32, Ptr) -> u32).1,
        ),
        (
            "d3dx9_38.dll",
            "D3DXCreateTextureFromFileInMemory",
            entry!(0, d3dx::create_texture_from_file_in_memory(Ptr, Ptr, u32, Ptr) -> u32).1,
        ),
        (
            "d3dx9_38.dll",
            "D3DXCreateCubeTextureFromFileInMemory",
            entry!(0, d3dx::create_cube_texture_from_file_in_memory(Ptr, Ptr, u32, Ptr) -> u32).1,
        ),
        (
            k,
            "CreateMutexA",
            entry!(0, window::create_mutex_a(u32, u32, Ptr) -> u32).1,
        ),
        (
            "USER32.dll",
            "MessageBoxA",
            entry!(0, window::message_box_a(u32, Ptr, Ptr, u32) -> u32).1,
        ),
        (k, "ExitProcess", entry!(0, window::exit_process(u32)).1),
        (
            "SHELL32.dll",
            "ShellExecuteA",
            entry!(0, window::shell_execute_a(u32, u32, Ptr, u32, u32, u32) -> u32).1,
        ),
        (
            k,
            "IsDebuggerPresent",
            entry!(0, window::is_debugger_present() -> u32).1,
        ),
        (
            "USER32.dll",
            "FindWindowA",
            entry!(0, window::find_window_a(u32, Ptr) -> u32).1,
        ),
        (
            "USER32.dll",
            "SetForegroundWindow",
            entry!(0, window::set_foreground_window(u32) -> u32).1,
        ),
        (
            k,
            "GetCommandLineW",
            entry!(0, window::get_command_line_w() -> u32).1,
        ),
        (
            "SHELL32.dll",
            "CommandLineToArgvW",
            entry!(0, window::command_line_to_argv_w(Ptr, Ptr) -> u32).1,
        ),
        (k, "LocalFree", entry!(0, window::local_free(u32) -> u32).1),
        (
            "USER32.dll",
            "LoadIconA",
            entry!(0, window::load_icon_a(u32, u32) -> u32).1,
        ),
        (
            "GDI32.dll",
            "GetStockObject",
            entry!(0, window::get_stock_object(u32) -> u32).1,
        ),
        (
            "USER32.dll",
            "RegisterClassA",
            entry!(0, window::register_class_a(Ptr) -> u32).1,
        ),
        (
            "USER32.dll",
            "AdjustWindowRect",
            entry!(0, window::adjust_window_rect(Ptr, u32, u32) -> u32).1,
        ),
        (
            "USER32.dll",
            "AdjustWindowRectEx",
            entry!(0, window::adjust_window_rect_ex(Ptr, u32, u32, u32) -> u32).1,
        ),
        (
            "USER32.dll",
            "CreateWindowExA",
            entry!(0, window::create_window_ex_a(u32, u32, Ptr, u32, i32, i32, i32, i32, u32, u32, u32, u32) -> u32).1,
        ),
        (
            "USER32.dll",
            "GetWindowLongA",
            entry!(0, window::get_window_long_a(u32, i32) -> u32).1,
        ),
        (
            "USER32.dll",
            "GetClassLongA",
            entry!(0, window::get_class_long_a(u32, i32) -> u32).1,
        ),
        (
            "USER32.dll",
            "SetWindowTextA",
            entry!(0, window::set_window_text_a(u32, Ptr) -> u32).1,
        ),
        (
            "USER32.dll",
            "SetWindowPos",
            entry!(0, window::set_window_pos(u32, u32, i32, i32, i32, i32, u32) -> u32).1,
        ),
        (
            "USER32.dll",
            "PeekMessageA",
            entry!(0, window::peek_message_a(Ptr, u32, u32, u32, u32) -> u32).1,
        ),
        (
            "USER32.dll",
            "TranslateMessage",
            entry!(0, window::translate_message(Ptr) -> u32).1,
        ),
        (
            "USER32.dll",
            "DispatchMessageA",
            entry!(0, window::dispatch_message_a(Ptr) -> u32).1,
        ),
        (
            "USER32.dll",
            "DefWindowProcA",
            entry!(0, window::def_window_proc_a(u32, u32, u32, u32) -> u32).1,
        ),
        (
            k,
            "GetPrivateProfileIntA",
            entry!(0, ini::get_private_profile_int_a(Ptr, Ptr, u32, Ptr) -> u32).1,
        ),
        (
            k,
            "GetFileAttributesA",
            entry!(0, files::get_file_attributes_a(Ptr) -> u32).1,
        ),
        (
            k,
            "CreateDirectoryA",
            entry!(0, files::create_directory_a(Ptr, u32) -> u32).1,
        ),
        (k, "DeleteFileA", entry!(0, files::delete_file_a(Ptr) -> u32).1),
        (
            k,
            "CopyFileA",
            entry!(0, files::copy_file_a(Ptr, Ptr, u32) -> u32).1,
        ),
        (
            k,
            "MoveFileA",
            entry!(0, files::move_file_a(Ptr, Ptr) -> u32).1,
        ),
        (
            "SHELL32.dll",
            "SHGetFolderPathA",
            entry!(0, files::sh_get_folder_path_a(u32, u32, u32, u32, Ptr) -> u32).1,
        ),
        (
            "ADVAPI32.dll",
            "GetUserNameA",
            entry!(0, window::get_user_name_a(Ptr, Ptr) -> u32).1,
        ),
        (
            "steam_api.dll",
            "SteamAPI_Init",
            entry!(0, window::steam_api_init() -> u32).1,
        ),
        (
            "steam_api.dll",
            "SteamAPI_RegisterCallback",
            entry!(0, window::steam_api_register_callback(Ptr, u32)).1,
        ),
        (
            "steam_api.dll",
            "SteamAPI_UnregisterCallback",
            entry!(0, window::steam_api_unregister_callback(Ptr)).1,
        ),
        // The platform5 imports (slot a04): begin.
        (
            "steam_api.dll",
            "SteamAPI_IsSteamRunning",
            entry!(0, window::steam_api_is_steam_running() -> u32).1,
        ),
        (
            "steam_api.dll",
            "SteamUserStats",
            entry!(0, window::steam_user_stats() -> u32).1,
        ),
        (
            "steam_api.dll",
            "SteamFriends",
            entry!(0, window::steam_friends() -> u32).1,
        ),
        (
            "steam_api.dll",
            "SteamUtils",
            entry!(0, window::steam_utils() -> u32).1,
        ),
        (
            "steam_api.dll",
            "SteamUser",
            entry!(0, window::steam_user() -> u32).1,
        ),
        (
            "steam_api.dll",
            "SteamAPI_RunCallbacks",
            entry!(0, window::steam_api_run_callbacks()).1,
        ),
        (
            "steam_api.dll",
            "SteamAPI_Shutdown",
            entry!(0, window::steam_api_shutdown()).1,
        ),
        (
            "steam_api.dll",
            "SteamApps",
            entry!(0, window::steam_apps() -> u32).1,
        ),
        (
            k,
            "GetModuleFileNameA",
            entry!(0, process::get_module_file_name_a(u32, Ptr, u32) -> u32).1,
        ),
        (
            k,
            "GetCommandLineA",
            entry!(0, process::get_command_line_a() -> u32).1,
        ),
        (
            k,
            "GetEnvironmentStringsW",
            entry!(0, process::get_environment_strings_w() -> u32).1,
        ),
        (
            k,
            "FreeEnvironmentStringsW",
            entry!(0, process::free_environment_strings_w(u32) -> u32).1,
        ),
        (
            k,
            "GetCurrentProcessId",
            entry!(0, process::get_current_process_id() -> u32).1,
        ),
        (
            k,
            "GlobalMemoryStatus",
            entry!(0, process::global_memory_status(Ptr)).1,
        ),
        (
            k,
            "GlobalMemoryStatusEx",
            entry!(0, process::global_memory_status_ex(Ptr) -> u32).1,
        ),
        (
            k,
            "HeapFree",
            entry!(0, process::heap_free(u32, u32, u32) -> u32).1,
        ),
        (
            k,
            "HeapReAlloc",
            entry!(0, process::heap_re_alloc(u32, u32, u32, u32) -> u32).1,
        ),
        (
            k,
            "CreateFileW",
            entry!(0, files::create_file_w(Ptr, u32, u32, u32, u32, u32, u32) -> u32).1,
        ),
        (
            k,
            "GetFileSizeEx",
            entry!(0, files::get_file_size_ex(u32, Ptr) -> u32).1,
        ),
        (
            k,
            "SystemTimeToTzSpecificLocalTime",
            entry!(0, time::system_time_to_tz_specific_local_time(Ptr, Ptr, Ptr) -> u32).1,
        ),
        (
            k,
            "SetUnhandledExceptionFilter",
            entry!(0, process::set_unhandled_exception_filter(u32) -> u32).1,
        ),
        (
            k,
            "GetStringTypeW",
            entry!(0, nls::get_string_type_w(u32, Ptr, i32, Ptr) -> u32).1,
        ),
        // The platform5 imports: end.
        (
            "DSOUND.dll",
            "#11",
            entry!(0, dsound::direct_sound_create8(u32, Ptr, u32) -> u32).1,
        ),
        (
            "ole32.dll",
            "CoInitialize",
            entry!(0, dsound::co_initialize(u32) -> u32).1,
        ),
        (
            "DINPUT8.dll",
            "DirectInput8Create",
            entry!(0, dinput::direct_input8_create(u32, u32, Ptr, Ptr, u32) -> u32).1,
        ),
        (
            k,
            "CreateFileA",
            entry!(0, files::create_file_a(Ptr, u32, u32, u32, u32, u32, u32) -> u32).1,
        ),
        (k, "GetFileType", entry!(0, files::get_file_type(u32) -> u32).1),
        (
            k,
            "SetFilePointer",
            entry!(0, files::set_file_pointer(u32, u32, Ptr, u32) -> u32).1,
        ),
        (
            k,
            "WriteFile",
            entry!(0, files::write_file(u32, Ptr, u32, Ptr, u32) -> i32).1,
        ),
        (
            k,
            "ReadFile",
            entry!(0, files::read_file(u32, Ptr, u32, Ptr, u32) -> i32).1,
        ),
        (
            k,
            "FindFirstFileA",
            entry!(0, files::find_first_file_a(Ptr, Ptr) -> u32).1,
        ),
        (
            k,
            "FindNextFileA",
            entry!(0, files::find_next_file_a(u32, Ptr) -> u32).1,
        ),
        (
            k,
            "CompareFileTime",
            entry!(0, files::compare_file_time(Ptr, Ptr) -> i32).1,
        ),
        (k, "FindClose", entry!(0, files::find_close(u32) -> u32).1),
        (
            k,
            "GetFullPathNameA",
            entry!(0, files::get_full_path_name_a(Ptr, u32, Ptr, Ptr) -> u32).1,
        ),
        (
            k,
            "GetSystemTimeAsFileTime",
            entry!(0, time::get_system_time_as_file_time(Ptr)).1,
        ),
        (
            k,
            "GetTimeZoneInformation",
            entry!(0, time::get_time_zone_information(Ptr) -> u32).1,
        ),
        (k, "GetACP", entry!(0, d3d9::get_acp() -> u32).1),
        (k, "GetOEMCP", entry!(0, d3d9::get_oemcp() -> u32).1),
        (
            k,
            "IsValidCodePage",
            entry!(0, d3d9::is_valid_code_page(u32) -> u32).1,
        ),
        (k, "GetCPInfo", entry!(0, d3d9::get_cp_info(u32, Ptr) -> u32).1),
        (
            k,
            "FileTimeToLocalFileTime",
            entry!(0, time::file_time_to_local_file_time(Ptr, Ptr) -> u32).1,
        ),
        (k, "GetLocalTime", entry!(0, time::get_local_time(Ptr)).1),
        (
            k,
            "FileTimeToSystemTime",
            entry!(0, time::file_time_to_system_time(Ptr, Ptr) -> u32).1,
        ),
        (
            k,
            "WideCharToMultiByte",
            entry!(0, nls::wide_char_to_multi_byte(u32, u32, Ptr, i32, Ptr, i32, Ptr, Ptr) -> u32).1,
        ),
        // The Bink imports (`bink`, slot a11): begin.
        (
            "binkw32.dll",
            "_BinkSetSoundSystem@8",
            entry!(0, bink::set_sound_system(u32, u32) -> i32).1,
        ),
        (
            "binkw32.dll",
            "_BinkOpenDirectSound@4",
            entry!(0, bink::open_direct_sound(u32) -> u32).1,
        ),
        (
            "binkw32.dll",
            "_BinkOpen@8",
            entry!(0, bink::open(Ptr, u32) -> u32).1,
        ),
        (
            "binkw32.dll",
            "_BinkClose@4",
            entry!(0, bink::close(u32)).1,
        ),
        (
            "binkw32.dll",
            "_BinkDoFrame@4",
            entry!(0, bink::do_frame(u32) -> i32).1,
        ),
        (
            "binkw32.dll",
            "_BinkNextFrame@4",
            entry!(0, bink::next_frame(u32)).1,
        ),
        (
            "binkw32.dll",
            "_BinkWait@4",
            entry!(0, bink::wait(u32) -> i32).1,
        ),
        (
            "binkw32.dll",
            "_BinkPause@8",
            entry!(0, bink::pause(u32, i32) -> i32).1,
        ),
        (
            "binkw32.dll",
            "_BinkCopyToBufferRect@44",
            entry!(0, bink::copy_to_buffer_rect(u32, Ptr, i32, u32, u32, u32, u32, u32, u32, u32, u32) -> i32).1,
        ),
        // The Bink imports: end.
        // The Ogg Vorbis imports (`vorbisfile`, slot a11): begin.
        (
            "libvorbisfile.dll",
            "ov_open_callbacks",
            entry!(0, vorbisfile::ov_open_callbacks(u32, Ptr, u32, i32, u32, u32, u32, u32) -> i32).1,
        ),
        (
            "libvorbisfile.dll",
            "ov_info",
            entry!(0, vorbisfile::ov_info(Ptr, i32) -> u32).1,
        ),
        (
            "libvorbisfile.dll",
            "ov_seekable",
            entry!(0, vorbisfile::ov_seekable(Ptr) -> i32).1,
        ),
        (
            "libvorbisfile.dll",
            "ov_pcm_total",
            entry!(0, vorbisfile::ov_pcm_total(Ptr, i32) -> u64).1,
        ),
        (
            "libvorbisfile.dll",
            "ov_read",
            entry!(0, vorbisfile::ov_read(Ptr, u32, i32, i32, i32, i32, Ptr) -> i32).1,
        ),
        (
            "libvorbisfile.dll",
            "ov_clear",
            entry!(0, vorbisfile::ov_clear(Ptr) -> i32).1,
        ),
        // The Ogg Vorbis imports: end.
        // The sound imports (`mmio`, `dsound`, slot a11): begin.
        (
            "WINMM.dll",
            "mmioOpenA",
            entry!(0, mmio::mmio_open_a(Ptr, Ptr, u32) -> u32).1,
        ),
        (
            "WINMM.dll",
            "mmioClose",
            entry!(0, mmio::mmio_close(u32, u32) -> u32).1,
        ),
        (
            "WINMM.dll",
            "mmioRead",
            entry!(0, mmio::mmio_read(u32, Ptr, i32) -> i32).1,
        ),
        (
            "WINMM.dll",
            "mmioDescend",
            entry!(0, mmio::mmio_descend(u32, Ptr, Ptr, u32) -> u32).1,
        ),
        (
            "WINMM.dll",
            "mmioAscend",
            entry!(0, mmio::mmio_ascend(u32, Ptr, u32) -> u32).1,
        ),
        (
            "WINMM.dll",
            "mmioGetInfo",
            entry!(0, mmio::mmio_get_info(u32, Ptr, u32) -> u32).1,
        ),
        (
            "WINMM.dll",
            "mmioAdvance",
            entry!(0, mmio::mmio_advance(u32, Ptr, u32) -> u32).1,
        ),
        (
            "ole32.dll",
            "CoCreateInstance",
            entry!(0, dsound::co_create_instance(Ptr, u32, u32, Ptr, Ptr) -> u32).1,
        ),
        // The sound imports: end.
        // The code page conversions (`nls`): on Windows through Windows' own (what they answer is
        // the machine's); elsewhere by Windows' measured tables (`code_page`).
        (
            k,
            "MultiByteToWideChar",
            entry!(0, nls::multi_byte_to_wide_char(u32, u32, Ptr, i32, Ptr, i32) -> u32).1,
        ),
        (
            k,
            "LCMapStringW",
            entry!(0, nls::lc_map_string_w(u32, u32, Ptr, i32, Ptr, i32) -> u32).1,
        ),
    ];
    // Off Windows the two shader profile getters by the device's caps (`d3dx::profiles`); the
    // compiler itself stays Windows only.
    #[cfg(not(windows))]
    imports.extend([
        (
            "d3dx9_38.dll",
            "D3DXGetVertexShaderProfile",
            entry!(0, d3dx::profiles::get_vertex_shader_profile(Ptr) -> u32).1,
        ),
        (
            "d3dx9_38.dll",
            "D3DXGetPixelShaderProfile",
            entry!(0, d3dx::profiles::get_pixel_shader_profile(Ptr) -> u32).1,
        ),
    ]);
    // The shader compiler through the player's own d3dx9_38.dll (ADR-0008, Windows only).
    #[cfg(windows)]
    imports.extend([
        (
            "d3dx9_38.dll",
            "D3DXCompileShader",
            entry!(0, d3dxreal::compile_shader(Ptr, u32, Ptr, Ptr, Ptr, Ptr, u32, Ptr, Ptr, Ptr) -> u32).1,
        ),
        (
            "d3dx9_38.dll",
            "D3DXGetShaderConstantTable",
            entry!(0, d3dxreal::get_shader_constant_table(Ptr, Ptr) -> u32).1,
        ),
        (
            "d3dx9_38.dll",
            "D3DXGetVertexShaderProfile",
            entry!(0, d3dxreal::get_vertex_shader_profile(Ptr) -> u32).1,
        ),
        (
            "d3dx9_38.dll",
            "D3DXGetPixelShaderProfile",
            entry!(0, d3dxreal::get_pixel_shader_profile(Ptr) -> u32).1,
        ),
        (
            "d3dx9_38.dll",
            "D3DXCreateBuffer",
            entry!(0, d3dxreal::create_buffer(u32, Ptr) -> u32).1,
        ),
        (
            "d3dx9_38.dll",
            "D3DXAssembleShader",
            entry!(0, d3dxreal::assemble_shader(Ptr, u32, Ptr, Ptr, u32, Ptr, Ptr) -> u32).1,
        ),
    ]);
    // GOG 55068's PE imports name GalaxyWrp.dll at the same IAT slots as
    // Steam's API (measured from the user's executable, 2026-11-19). Keep
    // the existing offline/no-client model and ABI for those same exports;
    // this does not load GalaxyWrp.dll or provide Galaxy achievements.
    let gog: Vec<_> = imports
        .iter()
        .filter(|(dll, _, _)| dll.eq_ignore_ascii_case("steam_api.dll"))
        .map(|(_, name, function)| ("GalaxyWrp.dll", *name, *function))
        .collect();
    imports.extend(gog);
    imports
}

// This crate's unit tests: `Engine::new()` registers the core's functions and this layer's.
#[cfg(test)]
engine_core::assemble!(units::funcs);

/// In this crate's tests, the core's `imports` with this layer installed first: a test may ask
/// for the table before any `Engine::new` has run on any thread. (Outside the tests the table
/// is only read for an engine that exists, `Engine::register_imports`.)
#[cfg(test)]
pub fn imports() -> Vec<(&'static str, &'static str, AbiFn)> {
    install_layer(&LAYER);
    engine_core::units::platform::imports()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// `register_imports` takes the first entry for a (DLL, name), so the order of the core's
    /// imports and this layer's cannot matter while no name is in the table twice.
    #[test]
    fn every_import_is_answered_by_one_function() {
        let table = imports();
        let mut seen = std::collections::HashSet::new();
        for (dll, name, _) in &table {
            assert!(
                seen.insert((dll.to_ascii_lowercase(), *name)),
                "{dll} {name} is in the import table twice"
            );
        }
        // The 195 of the table before the layer moved out of `engine-core` (6 are Windows only),
        // `GlobalMemoryStatus(Ex)`, `MultiByteToWideChar` and `LCMapStringW`, and `DefWindowProcA`
        // (the game's `WM_MOUSEMOVE`, `window::post_mouse_move`), and `SetThreadIdealProcessor`
        // (Havok's worker threads, `engine-core`'s table).
        // The twelve `WSOCK32.dll` ordinals of the Visual Debugger's server (`winsock`).
        // Off Windows also the two shader profile getters (`d3dx::profiles`).
        assert_eq!(table.len(), if cfg!(windows) { 224 } else { 220 });
    }

    /// The owned GOG executable's actual wrapper imports all resolve. No
    /// executable data is included in this repository.
    #[test]
    fn gog_wrapper_imports_when_given() {
        let Ok(path) = std::env::var("NV_GOG_EXE") else {
            return;
        };
        let file = std::fs::read(&path).unwrap();
        let actual = engine_core::exe::imports(&file).unwrap();
        let table = imports();
        let wrapper: Vec<_> = actual
            .iter()
            .filter(|i| i.dll.eq_ignore_ascii_case("GalaxyWrp.dll"))
            .collect();
        assert_eq!(wrapper.len(), 11);
        for import in wrapper {
            assert!(
                table
                    .iter()
                    .any(|(dll, name, _)| dll.eq_ignore_ascii_case(&import.dll)
                        && *name == import.name),
                "unanswered {} {}",
                import.dll,
                import.name
            );
        }
    }

    /// The PE table's measured wrapper exports, represented by artificial
    /// imports rather than game data, register and answer in no-client mode.
    #[test]
    fn gog_wrapper_exports_resolve_without_game_files() {
        let exports = [
            "SteamFriends",
            "SteamAPI_Init",
            "SteamAPI_UnregisterCallback",
            "SteamAPI_Shutdown",
            "SteamUser",
            "SteamAPI_RunCallbacks",
            "SteamAPI_RegisterCallback",
            "SteamUserStats",
            "SteamApps",
            "SteamAPI_IsSteamRunning",
            "SteamUtils",
        ];
        let imports: Vec<_> = exports
            .iter()
            .enumerate()
            .map(|(i, name)| engine_core::exe::Import {
                slot: 0x0300_0000 + i as u32 * 4,
                dll: "GalaxyWrp.dll".to_owned(),
                name: (*name).to_owned(),
            })
            .collect();
        let mut e = Engine::new();
        assert_eq!(e.register_imports(&imports), 11);
        for (index, name) in exports.iter().enumerate() {
            let slot = imports[index].slot;
            match *name {
                "SteamAPI_RegisterCallback" => {
                    e.call(slot, &[0, 100]);
                }
                "SteamAPI_UnregisterCallback" => {
                    e.call(slot, &[0]);
                }
                "SteamAPI_Shutdown" | "SteamAPI_RunCallbacks" => {
                    e.call(slot, &[]);
                }
                _ => assert_eq!(e.call(slot, &[]).u32(), 0, "{name}"),
            }
        }
    }

    /// Not a check: the rows of `engine-core`'s `allocations_per_operation_of_the_kernel` whose
    /// imports are this layer's (`cargo test --release -p engine-platform --lib allocations_per
    /// -- --ignored --nocapture`).
    #[test]
    #[ignore]
    fn allocations_per_operation_of_the_message_imports() {
        use crate::alloc_count::{per_run, row};
        let mut e = Engine::new();
        let table = imports();
        let slot = |name: &str| {
            0x7f00_0000 + 4 * table.iter().position(|(_, n, _)| *n == name).unwrap() as u32
        };
        for (i, (_, _, f)) in table.iter().enumerate() {
            e.register(0x7f00_0000 + 4 * i as u32, *f);
        }
        let message = e.mem.alloc(0x1c);
        for (what, name, args) in [
            ("GetAsyncKeyState", "GetAsyncKeyState", vec![0x09]),
            (
                "PeekMessageA, none",
                "PeekMessageA",
                vec![message, 0, 0, 0, 1],
            ),
        ] {
            let f = slot(name);
            row(
                &format!("kernel {what}"),
                per_run(1000, || {
                    e.call(f, &args);
                }),
            );
        }
    }
}
