//! The new lighting's GPU tests through stage 1's native path (`measure\dx9-removal` DESIGN F, PR
//! 1.4: the new lighting fed from packets): each test's backend sits behind a transcoder
//! ([`d3d9_stream::native::Transcoder`]) that hands the commands on as they came, or turns the draws
//! and the sets they use into a native section's packets (`Cmd::Packets`, drawn from the executor's
//! native block as the game side's sections are), each draw handed over at once unless a test
//! asks for whole chunks ([`each_draw_here`]). Since stage 2's PR 2.0 the clears, the targets, the
//! copies, the queries' `Issue` and the new lighting's words are packet entries too; the uploads,
//! the presents and the other commands go on after the packets before them, as the game side's
//! boundary sends them.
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
    /// Whether this thread's next transcoders hand each draw over at once ([`each_draw_here`]).
    static EACH: Cell<bool> = const { Cell::new(true) };
    /// The most chunks a transcoder of this thread had handed over when its device was read.
    static HANDED: Cell<u64> = const { Cell::new(0) };
}

/// The backends this thread makes from now on send packets (`Some(true)`) or commands
/// (`Some(false)`), whatever `NV_WGPU_FRAME_NATIVE` says; `None`: as it says.
pub fn packets_here(on: Option<bool>) {
    HERE.with(|h| h.set(on));
}

/// This thread's next transcoders hand each draw over at once (`true`, the default), or hold the
/// packets until a command they do not take or a read of the device: many draws a chunk, as in
/// the game (`false`).
pub fn each_draw_here(on: bool) {
    EACH.with(|e| e.set(on));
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
        t.each_draw = EACH.with(Cell::get);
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
    /// What the transcoder took so far handed over first (a clear or a word after the last draw,
    /// the draws a whole chunk holds).
    fn device(&mut self) -> Option<&mut d3d9_wgpu::device::Device> {
        self.flush();
        HANDED.with(|h| h.set(h.get().max(self.chunks)));
        self.inner.device()
    }
}

/// `make` run on this thread once through commands and once through packets: both results (the
/// commands' first); none when it makes none (no GPU adapter). The packet run must have handed
/// packets over (a device read after a chunk at least), so the compare is not commands twice.
pub fn both_ways<T>(mut make: impl FnMut() -> Option<T>) -> Option<(T, T)> {
    packets_here(Some(false));
    let commands = make();
    HANDED.with(|h| h.set(0));
    packets_here(Some(true));
    let packets = make();
    packets_here(None);
    let (commands, packets) = (commands?, packets?);
    let handed = HANDED.with(Cell::get);
    assert!(handed > 0, "the packet run handed no packets over");
    Some((commands, packets))
}
