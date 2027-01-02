//! # LibraryMountain::ProcessManagement::GroveManagement::Lifecycle::ReleaseSessionScope: releases the previous extension-host session scope before spawning the next generation

/// Releases the previous extension-host session scope before spawning the
/// next generation: file-system providers, reserved subscriptions,
/// shared-storage watches, sync keys and ext-host terminal ownership.
pub fn Fn() {
	crate::ProcessManagement::CocoonManagement::Lifecycle::ReleaseSessionScope::Fn();
}
