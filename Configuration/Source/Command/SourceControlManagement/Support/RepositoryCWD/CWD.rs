//! # LibraryMountain::Command::SourceControlManagement::Support::RepositoryCWD::CWD: default working directory
//!
//! ## Contract
//!
//! - `Fn(State) -> Result<String, String>`: resolves the working directory with
//!   no `RootURI`, so the first workspace folder is chosen.
//! - Refuses a missing workspace folder with `"No workspace folder open - SCM
//!   commands require a repository root"` (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Never supplies a `RootURI`; a provider's own root is not consulted, so a
//!   multi-root workspace always runs git in the first folder.

/// Returns the working directory for SCM git subprocesses, using the first
/// workspace folder.
///
/// # Errors
///
/// Returns `"No workspace folder open - SCM commands require a repository
/// root"` when no workspace folder resolves to a local path.
pub fn Fn(State: &Arc<ApplicationState>) -> Result<String, String> {
	super::Resolve::Fn(State, None)
}

use std::sync::Arc;

use crate::ApplicationState::State::ApplicationState::StateApplicationState as ApplicationState;
