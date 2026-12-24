//! # LibraryMountain::IPC::WindServiceHandlers::Native::NativeHost::Shell::Capture::ScreenCapture::Get_Screenshot::Fn: Get_Screenshot
//!

use serde_json::{Value, json};

/// Captures the full screen or argument-0 rectangle and returns PNG bytes.
///
/// Always returns `Ok`; failures and non-macOS hosts answer `null`.
pub async fn Fn(Arguments:&[Value]) -> Result<Value, String> {
	let mut Args:Vec<String> = vec!["-x".into(), "-t".into(), "png".into()];

	if let Some(Rect) = Arguments.first().and_then(|Each| Each.as_object()) {
		let Number = |Key:&str| -> f64 {
			Rect.get(Key).and_then(Value::as_f64).unwrap_or(0.0)
		};

		let (X, Y, Width, Height) =
			(Number("x"), Number("y"), Number("width"), Number("height"));

		if Width > 0.0 && Height > 0.0 {
			Args.push("-R".into());

			Args.push(format!(
				"{},{},{},{}",
				X as i64, Y as i64, Width as i64, Height as i64
			));
		}
	}

	super::Capture::Fn(Args).await
}
