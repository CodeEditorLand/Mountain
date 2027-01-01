//! # LibraryMountain::Route::URL::Remote_URL: remote workbench URL

/// Remote workbench URL from `LandRemoteURL` (trimmed; empty when unset).
pub fn Fn() -> String {

	Hosted::Environment::Read::String("LandRemoteURL")
		.map(|Value| Value.trim().to_string())
		.filter(|Value| !Value.is_empty())
		.unwrap_or_default()
}
