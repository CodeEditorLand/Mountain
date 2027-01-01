//! # LibraryMountain::Route::URL::Set_Dev_URL: publish the Tauri dev URL

/// Publish the Tauri dev URL as the fallback for `Dev_URL`.
pub fn Fn(Value:&str) {

	let Value = Value.trim();

	if !Value.is_empty() {
		let _ = super::Dev_URL_Fallback::Const.set(Value.to_string());
	}
}
