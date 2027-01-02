//! # LibraryMountain::Environment::Runtime::Terminal::Discovery::HostProbe: host probe backed by the existing Mountain discovery functions
//!
//! The host filesystem/environment probe supplied to
//! `Common::Terminal::Resolve`, which owns profile resolution.

/// Host probe backed by the existing Mountain discovery functions.
pub(crate) struct HostProbe;

impl Common::Terminal::Resolve::Probe for HostProbe {
	fn FindExecutable(&self, Name: &str) -> Option<String> {
		super::FindExecutable::Fn(Name)
	}

	fn GitBashPath(&self) -> Option<String> { super::GitBashPath::Fn() }

	fn Environment(&self, Key: &str) -> Option<String> {
		Hosted::Environment::Read::String(Key)
	}

	fn IsFile(&self, Path: &str) -> bool {
		std::path::Path::new(Path).is_file()
	}
}
