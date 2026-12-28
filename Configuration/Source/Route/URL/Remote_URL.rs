//! # LibraryMountain::Route::URL::Remote_URL: remote workbench URL

/// Remote workbench URL from `LandRemoteURL` (trimmed; empty when unset).
pub fn Fn() -> String {

	std::env::var("LandRemoteURL")
		.ok()
		.map(|Value| Value.trim().to_string())
		.filter(|Value| !Value.is_empty())
		.unwrap_or_default()
}
