//! # LibraryMountain::Environment::Runtime::Terminal::Discovery::ResolveNamedShell: resolves a profile name to its executable
//!
//! Thin adapter over `Common::Terminal::Resolve::ResolveNamedShell`: the shell
//! table owns aliases and candidate order.

/// Resolves a profile name to its executable.
pub(crate) fn Fn(Name: &str) -> Option<String> {
	Common::Terminal::Resolve::ResolveNamedShell(
		&super::HostProbe::HostProbe,
		Common::Terminal::Platform::Current(),
		Name,
	)
}
