//! # LibraryMountain::IPC::WindServiceHandlers::Native::NativeHost::Shell::Open::OpenExternal::URI::SchemeOf: URI scheme

/// Lowercases the scheme part of `URI` (text before the first `:`).
pub(in crate::IPC::WindServiceHandlers::Native::NativeHost::Shell::Open::OpenExternal) fn Fn(
	URI:&str,
) -> String {

	Hosted::URL::Scheme::Fn(URI).unwrap_or_default()
}
