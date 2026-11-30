//! The new lighting's GPU tests through stage 1's native path (`measure\dx9-removal` DESIGN F, PR
//! 1.4: the new lighting fed from packets): each test's backend sits behind a transcoder
//! ([`d3d9_stream::native::Transcoder`]) that hands the commands on as they came, or turns the draws
//! and the sets they use into a native section's packets (`Cmd::Packets`, drawn from the executor's
//! native block as the game side's sections are), each draw handed over at once. Every other
//! command (the clears, the new lighting's words, uploads, targets, presents) goes on after the
//! packets before it, as the game side's boundary sends it.
//!
//! `NV_WGPU_FRAME_NATIVE=1` sends a whole test file through packets (as `tests/frame.rs`);
//! [`packets_here`] chooses for the backends a test makes on its own thread (the tests that compare
//! the two ways).

#![allow(dead_code)]

use d3d9_stream::native::Transcoder;
use d3d9_wgpu::WgpuBackend;
use std::cell::Cell;

/// A test's backend behind the transcoder.
pub type Gpu = Transcoder<WgpuBackend>;

thread_local! {
    static HERE: Cell<Option<bool>> = const { Cell::new(None) };
}

/// The backends this thread makes from now on send packets (`Some(true)`) or commands
/// (`Some(false)`), whatever `NV_WGPU_FRAME_NATIVE` says; `None`: as it says.
pub fn packets_here(on: Option<bool>) {
    HERE.with(|h| h.set(on));
}

/// Whether this thread's next backend sends packets.
pub fn packets() -> bool {
    HERE.with(Cell::get)
        .unwrap_or_else(|| std::env::var_os("NV_WGPU_FRAME_NATIVE").is_some_and(|v| v == "1"))
}

/// `b` (its device `device` made) behind the transcoder: through packets when [`packets`] says so.
pub fn wrap(b: WgpuBackend, device: u32) -> Gpu {
    if packets() {
        let mut t = Transcoder::new(b);
        t.each_draw = true;
        t.device = device;
        t
    } else {
        Transcoder::passing(b)
    }
}

/// The backend's device behind the transcoder ([`WgpuBackend::device`]).
pub trait Inner {
    fn device(&mut self) -> Option<&mut d3d9_wgpu::device::Device>;
}

impl Inner for Gpu {
    fn device(&mut self) -> Option<&mut d3d9_wgpu::device::Device> {
        self.inner.device()
    }
}

/// `make` run on this thread once through commands and once through packets: both results (the
/// commands' first); none when it makes none (no GPU adapter).
pub fn both_ways<T>(mut make: impl FnMut() -> Option<T>) -> Option<(T, T)> {
    packets_here(Some(false));
    let commands = make();
    packets_here(Some(true));
    let packets = make();
    packets_here(None);
    Some((commands?, packets?))
}
