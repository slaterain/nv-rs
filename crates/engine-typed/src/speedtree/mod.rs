//! The SpeedTree family: SpeedTreeRT, the tree library the game builds its trees' geometry with
//! (`crates/engine-speedtree`), native.
//!
//! **Threads.** A tree's geometry is computed when its model is made (`CSpeedTreeRT::Compute`,
//! `00b044a0`, from `BSTreeModel::InitFromBase`, `0066ac40`), and that runs from the loaders'
//! queued tree model (`QueuedTreeModel::Run`, `0043da00`, on the task threads) and from the tree
//! form's own load (`0050f810`, on main): [`Threads::Both`]. **Floats.** The float maths is native
//! at the running thread's precision (`crate::native::Real`): plain `f32` on main (24 bits), `f64`
//! locals rounded at each float store on the other threads (53 bits). A float the exe copies
//! through the x87 (`FLD`, `FSTP`) is quieted as the x87 quiets it.

use engine_core::typed::{Family, FamilyId, Threads};
use engine_core::AbiFn;

/// This family's bit: what each `typed_call!` of it names.
pub const FAMILY: FamilyId = FamilyId::new(50);

/// `NV_TYPED=speedtree:off` turns it off. On by default, proved by its differential tests (each
/// planted mutant caught) and review.
pub static SPEEDTREE: Family = Family {
    name: "speedtree",
    id: FAMILY,
    past_gate: true,
    threads: Threads::Both,
    stage2: false,
    funcs,
};

/// The family's functions, by exe address.
#[rustfmt::skip]
fn funcs() -> Vec<(u32, AbiFn)> {
    vec![]
}
