//! # LibraryMountain::Track::Effect::CreateEffectForRequest::Task::Definition::TaskSpec: flattened local-process task definition
//!
//! ## Contract
//!
//! - `Struct`: a task definition flattened into what a local process spawn
//!   needs (run id, name, source, definition, shell/process command, args, cwd,
//!   env and problem matchers).
//!
//! ## Limits
//!
//! - Holds no behaviour; `ParseTask::Fn` builds it and `SpawnLocalTask::Fn`
//!   consumes it.

/// A task definition flattened into what a local process spawn needs.
pub(in crate::Track::Effect::CreateEffectForRequest::Domains::Workspace::Task)

struct Struct
{

	/// Run id used in `ApplicationState.Feature.Tasks` and lifecycle events.
	pub(in crate::Track::Effect::CreateEffectForRequest::Domains::Workspace::Task) RunID:
		u64,

	/// Display name (task label / name).
	pub(in crate::Track::Effect::CreateEffectForRequest::Domains::Workspace::Task) Name:
		String,

	/// Task source label (extension or workspace).
	pub(in crate::Track::Effect::CreateEffectForRequest::Domains::Workspace::Task) Source:
		String,

	/// Original task definition, preserved for lifecycle notifications.
	pub(in crate::Track::Effect::CreateEffectForRequest::Domains::Workspace::Task) Definition:
		Value,

	/// Whether the command must run through a shell.
	pub(in crate::Track::Effect::CreateEffectForRequest::Domains::Workspace::Task) Shell:
		bool,

	/// Pre-built shell command line (`commandLine` or joined
	/// `command`+`args`).
	pub(in crate::Track::Effect::CreateEffectForRequest::Domains::Workspace::Task) CommandLine:
		Option<String>,

	/// Direct executable for `process` tasks.
	pub(in crate::Track::Effect::CreateEffectForRequest::Domains::Workspace::Task) Command:
		String,

	/// Direct arguments for `process` tasks.
	pub(in crate::Track::Effect::CreateEffectForRequest::Domains::Workspace::Task) Args:
		Vec<String>,

	/// Optional working directory.
	pub(in crate::Track::Effect::CreateEffectForRequest::Domains::Workspace::Task) Cwd:
		Option<String>,

	/// Environment overrides.
	pub(in crate::Track::Effect::CreateEffectForRequest::Domains::Workspace::Task) Env:
		Vec<(String, String)>,

	/// Problem matcher names declared on the task or its definition.
	pub(in crate::Track::Effect::CreateEffectForRequest::Domains::Workspace::Task) ProblemMatchers:
		Vec<Value>,
}

use serde_json::Value;
