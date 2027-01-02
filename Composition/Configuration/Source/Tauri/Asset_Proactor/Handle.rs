//! # MountainComposition::Tauri::Asset_Proactor::Handle: cheap cloneable handle to one running asset materialization session
//!
//! ## Contract
//!
//! - `Struct`: cheap cloneable handle to one running session; `Inner::Struct`
//!   carries the actor command port and the published view shared by clones.
//! - `Snapshot` returns the newest published session snapshot (lock-free, never
//!   awaits); `Subscribe` observes every newly published snapshot;
//!   `IsClosed::is_closed` reports whether the command port refuses new
//!   requests.
//! - `Plan` computes the pure plan for `Base` without writing anything; `Run`
//!   runs one job in an explicit `Vocabulary::Mode::Enum` and awaits its typed
//!   report; `Materialize` runs `Run(Base,
//!   Vocabulary::Mode::Enum::Materialize)`; `Submit` admits a detached job and
//!   returns its job id; `Cancel` cancels one live job; `Invalidate` supersedes
//!   every live job and returns the new generation.
//! - `Inner::ImplDrop`: dropping the last handle sends `Shutdown` (best effort
//!   outside a Tokio runtime) so the actor drains and ends.
//!
//! ## Limits
//!
//! - `Submit` does not retain finished reports: detached jobs are observed
//!   through `Snapshot`, `Subscribe`, the event sink and the bounded job
//!   ledger.
//! - `Snapshot` and `is_closed` need no runtime; `Entry::Start::Fn` requires a
//!   Tokio runtime context.

/// Cheap cloneable handle to one running asset materialization session.
#[derive(Clone)]
pub struct Struct {
	pub(super) Inner: Arc<Inner::Struct>,
}

pub mod Inner;

pub mod Snapshot;

pub mod Subscribe;

pub mod IsClosed;

pub mod Plan;

pub mod Run;

pub mod Materialize;

pub mod Submit;

pub mod Cancel;

pub mod Invalidate;

use std::sync::Arc;
