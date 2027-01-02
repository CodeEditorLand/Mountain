//! # LibraryMountain::IPC::WindServiceHandlers::DispatchMatch::Invoke::MountainIPCInvoke::Test::DomainFastPath::Uncovered_And_Unknown_Wires_Are_Not_Intercepted: uncovered, unknown and excluded wires are never intercepted

#[test]
pub fn Fn() {
	assert!(!Applies::Fn("", Native::Const));

	assert!(!Applies::Fn("unknown:wire", Native::Const));

	assert!(!Applies::Fn("file:stat", Native::Const));

	// `terminal:layoutInfo` is only the storage key used by
	// `localPty:get/setTerminalLayoutInfo`; it has no descriptor row and
	// must never be intercepted.
	assert!(!Applies::Fn("terminal:layoutInfo", Native::Const));

	// Admitted prefixes still only intercept descriptor-backed wires:
	// `keybinding:set` is not a descriptor row.
	assert!(!Applies::Fn("keybinding:set", Native::Const));

	// `decorations:get` queries a Cocoon provider on a cache miss and is
	// excluded from the classifier as well as from the descriptor table.
	assert!(!Applies::Fn(Wire::Decorations::Get::Const, Native::Const));

	// `progress:report` is high-frequency and has no descriptor row.
	assert!(!Applies::Fn(Wire::Progress::Report::Const, Native::Const));

	// Uncovered wires in the newly admitted families stay on the Echo
	// dispatcher even when their tiers are native.
	assert!(!Applies::Fn("git:status", Native::Const));

	assert!(!Applies::Fn("tasks:fetchTasks", Native::Const));

	assert!(!Applies::Fn("tasks:taskExecutions", Native::Const));

	// Provider-relay wires whose Echo arms await provider callbacks are
	// excluded from the classifier as well as from the descriptor table.
	assert!(!Applies::Fn("auth:getSessions", Native::Const));

	assert!(!Applies::Fn("debug:startDebugging", Native::Const));

	assert!(!Applies::Fn("debug:stopDebugging", Native::Const));

	assert!(!Applies::Fn("debug:getSessions", Native::Const));
}

use Store::Foundation::Vocabulary::IPC as Wire;

use super::super::{super::DomainFastPath::Applies, Support::Native};
