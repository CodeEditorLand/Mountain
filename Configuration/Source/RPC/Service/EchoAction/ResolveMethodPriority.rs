//! # LibraryMountain::RPC::Service::EchoAction::ResolveMethodPriority: wire-method lane map
//!
//! ## Contract
//!
//! - `Fn(Method) -> EchoPriority`: maps a gRPC wire method name to an Echo
//!   scheduler lane.
//! - `MUST` return `High` for `FileSystem.ReadFile`, `FileSystem.WriteFile`,
//!   `FileSystem.Stat`, `ShowInformationMessage`, `ShowWarningMessage`,
//!   `ShowErrorMessage`, `ExecuteContributedCommand` and `ShowTextDocument`
//!   (mechanism: `match` arm).
//! - `MUST` return `Low` for `FindFiles`, `FindTextInFiles`, `GitExec` and
//!   `WatchFile` (mechanism: `match` arm).
//! - `MUST` return `Normal` for every other method (mechanism: `_` arm).
//!
//! ## Limits
//!
//! - Does not reject unknown methods: anything unmatched falls back to
//!   `Normal`.
//! - Does not read a configuration table: the mapping is compiled in.
//! - The file's shape is a read contract: `Lower::Protocol::Source::Priority`
//!   parses `Fn`'s outer `match Method` arms, so renaming `Fn` or adding a
//!   non-path arm breaks that reader.

/// Maps a gRPC wire method name to an Echo scheduler priority lane.
pub fn Fn(Method:&str) -> EchoPriority {

	match Method {
		"FileSystem.ReadFile"
		| "FileSystem.WriteFile"
		| "FileSystem.Stat"
		| "ShowInformationMessage"
		| "ShowWarningMessage"
		| "ShowErrorMessage"
		| "ExecuteContributedCommand"
		| "ShowTextDocument" => EchoPriority::High,

		"FindFiles" | "FindTextInFiles" | "GitExec" | "WatchFile" => {
			EchoPriority::Low
		},

		_ => EchoPriority::Normal,
	}
}

use Echo::Task::Priority::TaskPriorityEnum as EchoPriority;
