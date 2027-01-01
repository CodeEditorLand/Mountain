//! # LibraryMountain::Route::URL::Dev_URL_Fallback: Tauri dev URL fallback

/// Tauri `build.devUrl` fallback set by `WindowBuild` when `LandDevURL` is
/// unset, so a normal `tauri dev` session reaches the Rest live provider.
pub(super) static Const: OnceLock<String> = OnceLock::new();

use std::sync::OnceLock;
