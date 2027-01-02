//! # LibraryMountain::Environment::Runtime::Terminal::Discovery::PlatformKey: returns the terminal platform key used by the platform-suffixed settings
//!
//! Thin adapter over `Common::Terminal::Platform`: the one terminal platform
//! detection and key owner.

/// Returns the terminal platform key used by the platform-suffixed settings.
pub fn Fn() -> &'static str {
	Common::Terminal::Platform::Key(Common::Terminal::Platform::Current())
}
