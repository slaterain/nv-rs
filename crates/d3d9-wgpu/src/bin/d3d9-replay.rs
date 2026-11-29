//! Replays a recording of the Direct3D 9 call stream (`d3d9_stream::wire`, recorded once from a
//! game run) into an offscreen wgpu backend (`d3d9-replay FILE`): `NV_SHOT` with `NV_SHOT_FRAMES`
//! or `NV_SHOT_LIST` captures its presents as the game run captured them, so `shot-diff` compares
//! the backend with the run's real Direct3D 9 frames without running the game again.
//! `NV_WGPU_CACHE=DIR` keeps the driver's compiled pipelines there between replays, as the game's
//! host does (`host::wgpu_cache_path`).
//! A check run's recording (`NV_DRAW_ITEMS=check`) holds two forms of the draws it could have
//! drawn from kept records (`d3d9_stream::Kept`): replayed as its old form (the default) or, with
//! `NV_REPLAY_ITEMS=items`, as its items; `shot-diff` between the two sets of captures shows what
//! the items change in the picture.
//! `NV_REPLAY_NATIVE=1`: every run of the commands a native section takes is drawn from its packets
//! (`d3d9_stream::native::Transcoder`, the Direct3D 9 removal's stage 1), so `shot-diff` against a
//! plain replay's captures shows what the native path changes in the picture.
fn main() {
    let path = std::env::args().nth(1).expect("the recording");
    let bytes = std::fs::read(path).expect("read");
    let mut b = d3d9_wgpu::WgpuBackend::new(d3d9_wgpu::Output::Offscreen);
    if let Some(dir) = std::env::var_os("NV_WGPU_CACHE") {
        b = b.with_cache_dir(dir.into());
    }
    let form = match std::env::var("NV_REPLAY_ITEMS").as_deref() {
        Ok("items") => d3d9_stream::kept::Form::Items,
        _ => d3d9_stream::kept::Form::Old,
    };
    let b = d3d9_stream::Kept::with_form(b, form);
    let mut b = if std::env::var_os("NV_REPLAY_NATIVE").is_some_and(|v| v == "1") {
        d3d9_stream::native::Transcoder::new(b)
    } else {
        d3d9_stream::native::Transcoder::passing(b)
    };
    let start = std::time::Instant::now();
    let n = d3d9_stream::wire::replay(&bytes, &mut b).expect("a recording");
    b.flush();
    let c = b.inner.counts();
    eprintln!(
        "{n} commands in {:?} ({form:?}: {c:?}; native: {} taken, {} chunks)",
        start.elapsed(),
        b.taken,
        b.chunks
    );
}
