//! # LibraryMountain::Binary::Host::DeepLink::Parse::Target: one external target
//!
//! ## Contract
//!
//! - `Enum`: one external target extracted from argv or a CLI launch flag:
//!   `Path(PathBuf)` for a file, directory or workspace file, `URI(String)` for
//!   any `scheme://...` token, `Goto(CLIGotoTargetRow)` for a `--Goto` spec,
//!   `Diff(Vec<PathBuf>)` for a `--Diff` pair, `Merge(Vec<PathBuf>)` for a
//!   `--Merge` quadruple and `Command(CLICommandInvocationRow)` for a
//!   post-restore workbench command.
//! - `MUST` stay cloneable and comparable so the pending-target queue can carry
//!   every variant (mechanism: owned values, JSON argument texts).
//!
//! ## Limits
//!
//! - Carries the parsed value only; the router decides how to open it.

/// One external target extracted from argv or a CLI launch flag.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Enum {

	/// A filesystem path (file, directory or `.code-workspace`).
	Path(PathBuf),

	/// A URI with a `scheme://` prefix.
	URI(String),

	/// A file opened at a line/character (`--Goto`).
	Goto(crate::CLI::GotoTarget::CLIGotoTargetRow),

	/// Two files opened in the diff editor (`--Diff`).
	Diff(Vec<PathBuf>),

	/// Two modified files, their base and the result in the merge editor
	/// (`--Merge`).
	Merge(Vec<PathBuf>),

	/// A workbench command executed once the workbench is restored
	/// (`--Command`).
	Command(crate::CLI::CommandInvocation::CLICommandInvocationRow),
}

use std::path::PathBuf;
