//! # LibraryMountain::Environment::Interface::WebviewProvider::Runtime::NowMilliseconds: fn

/// Current wall-clock time in unix milliseconds, saturating at 0.
pub(crate) fn Fn() -> u64 { Hosted::Time::Now_Millis::Fn() }
