//! # LibraryMountain::Track::Effect::CreateEffectForRequest::Task::Definition::ShellLine: shell command line builder
//!
//! ## Contract
//!
//! - `Fn(&TaskSpec::Struct) -> String`: builds the shell command line for
//!   `Spec` (or its direct process argv).
//!
//! ## Limits
//!
//! - Joins `args` with best-effort quoting; Windows `cmd.exe` escaping of
//!   embedded quotes is not exact.

/// Builds the shell command line for `Spec` (or its direct process argv).
pub(in crate::Track::Effect::CreateEffectForRequest::Domains::Workspace::Task) fn Fn(
	Spec:&super::TaskSpec::Struct,
) -> String {

	if let Some(Line) = &Spec.CommandLine {
		return Line.clone();
	}

	if Spec.Args.is_empty() {
		return Spec.Command.clone();
	}

	let Joined = Spec
		.Args
		.iter()
		.map(|Arg| super::QuoteArg::Fn(Arg))
		.collect::<Vec<_>>()
		.join(" ");

	format!("{} {}", Spec.Command, Joined)
}
