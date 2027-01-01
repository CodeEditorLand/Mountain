//! # LibraryMountain::IPC::WindServiceHandlers::Native::NativeHost::Shell::Capture::ScreenCapture::Capture_App_Window::Fn: Capture_App_Window

/// Captures the app window named by argument-0 `id` and returns PNG bytes.
///
/// Always returns `Ok`; a missing id, failure or non-macOS host answers `null`.
pub async fn Fn(Arguments:&[Value]) -> Result<Value, String> {

	let ID = Arguments
		.first()
		.and_then(|Each| Each.get("id"))
		.and_then(Value::as_u64);

	match ID {
		Some(ID) => {
			super::Capture::Fn(vec![
				"-x".into(),

				"-l".into(),

				ID.to_string(),

				"-t".into(),

				"png".into(),
			])
			.await
		},

		None => {
			Store::Foundation::Discard::Ack::Fn(
				Store::Foundation::Discard::Reason::DiscardReasonRow::New(
					"NativeHost:ScreenCapture",
				),
			)
		},
	}
}

use serde_json::{Value, json};
