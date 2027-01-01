//! # LibraryMountain::Test::RouteSmoke::Support::ChildGuard::ImplDrop: kill the child on drop

impl Drop for Child_Guard {

	fn drop(&mut self) {
		if let Some(mut Child) = self.0.take() {
			let _ = Child.kill();

			let _ = Child.wait();
		}
	}
}

use std::process::Child;

use crate::Support::ChildGuard::Struct::SupportChildGuard as Child_Guard;
