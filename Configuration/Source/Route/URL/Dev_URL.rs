//! # LibraryMountain::Route::URL::Dev_URL: live debug server URL

/// Live debug server URL from `LandDevURL` (trimmed; empty when unset),
/// falling back to the Tauri `build.devUrl` captured by `Set_Dev_URL`.
/// Release builds always return empty and use the embedded frontend.
pub fn Fn() -> String {

	if !cfg!(debug_assertions) {
		return String::new();
	}

	Hosted::Environment::Read::String("LandDevURL")
		.map(|Value| Value.trim().to_string())
		.filter(|Value| !Value.is_empty())
		.or_else(|| super::Dev_URL_Fallback::Const.get().cloned())
		.unwrap_or_default()
}
