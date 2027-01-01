//! # LibraryMountain::RunTime::Lifecycle::Workspace_Reload: switch the active workspace through the ordered lifecycle
//!
//! ## Contract
//!
//! - `Begin() -> Result<Run, Refusal>`: begins `Flow::Workspace_Reload`,
//!   records the `Quiesce` barrier and flushes every queued
//!   `Hosted::Persistence` store through `MementoStore::Flush_All` before the
//!   old workspace's storage is replaced (`Save_Persistence`).
//! - `Start(&mut Run)` records the `Start` phase after the new workspace
//!   configuration path is recorded; `Restore(&mut Run)` records the `Restore`
//!   phase after the new workspace memento is hydrated and the folders and
//!   `sky://workspace/enter` event are published.
//! - The workspace switch does not stop the process supervisor or release the
//!   extension-host session: the same renderer and Cocoon keep running, so
//!   those phases are not in this flow's plan.
//!
//! ## Limits
//!
//! - The caller (`Workspaces::EnterWorkSpace`) owns the workspace file parse,
//!   folder resolution and memento hydration; this module only owns the ordered
//!   phase barrier and the persistence flush.

/// Begins the workspace-reload flow and flushes queued persistence.
pub fn Begin() -> Result<Run, Refusal> {

	let mut Lifecycle = Run::Begin(Flow::Workspace_Reload)?;

	Lifecycle.Complete(Phase::Quiesce)?;

	MementoStore::Flush_All();

	Lifecycle.Complete(Phase::Save_Persistence)?;

	Ok(Lifecycle)
}

/// Records the `Start` phase after the new configuration path is recorded.
pub fn Start(Lifecycle:&mut Run) -> Result<(), Refusal> {

	Lifecycle.Complete(Phase::Start).map(|_| ())
}

/// Records the `Restore` phase after the new workspace is hydrated and
/// published.
pub fn Restore(Lifecycle:&mut Run) -> Result<(), Refusal> {

	Lifecycle.Complete(Phase::Restore).map(|_| ())
}

use crate::ApplicationState::Internal::Persistence::MementoStore;

use super::{Flow, Phase, Refusal, Run};
