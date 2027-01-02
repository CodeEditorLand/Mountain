//! # LibraryMountain::IPC::Common::ServiceInfo::ServiceInfo::AddDependency: append one dependency name to `Dependencies`

impl ServiceInfoServiceInfo {
	/// Append one dependency name to `Dependencies`.
	pub fn AddDependency(&mut self, Dependency: impl Into<String>) {
		self.Dependencies.push(Dependency.into());
	}
}

use super::*;
