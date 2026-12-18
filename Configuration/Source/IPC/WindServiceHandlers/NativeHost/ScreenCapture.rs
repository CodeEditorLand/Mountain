//! # Mountain::IPC::WindServiceHandlers::NativeHost::ScreenCapture
//!
//! ## What this is
//!
//! Wire methods `nativeHost:getScreenshot(rect?, options?)` and
//! `nativeHost:captureAppWindow(window, options?)`: on macOS runs
//! `screencapture -x -t png` (with `-R x,y,w,h` for a rectangle or `-l <id>`
//! for a window) into a temporary file and answers the PNG bytes as a JSON
//! array of `u8`.
//!
//! ## Why it exists
//!
//! Both calls fell through as unknown commands, so screenshot capture in the
//! workbench always came back empty. `screencapture` is the system tool that
//! already implements both shapes.
//!
//! ## What it refuses
//!
//! - A non-macOS host, a missing window id, a failed capture or an unreadable
//!   file: `null` (the caller treats it as "cannot capture"), never a partial
//!   image.
//! - A rectangle with zero width or height: ignored, full-screen capture runs.

use serde_json::{Value, json};

/// Run `screencapture` with `Args` plus a temporary target and read the PNG.
async fn Capture(mut Args:Vec<String>) -> Result<Value, String> {
	#[cfg(target_os = "macos")]
	{
		let Target = std::env::temp_dir().join(format!(
			"land-screenshot-{}.png",
			std::process::id()
		));

		Args.push(Target.to_string_lossy().to_string());

		let Status = tokio::process::Command::new("screencapture")
			.args(&Args)
			.status()
			.await;

		match Status {
			Ok(Status) if Status.success() => {
				match tokio::fs::read(&Target).await {
					Ok(Bytes) => {
						let _ = tokio::fs::remove_file(&Target).await;

						Ok(json!(Bytes))
					},

					Err(_) => {
						let _ = tokio::fs::remove_file(&Target).await;

						Ok(Value::Null)
					},
				}
			},

			_ => {
				let _ = tokio::fs::remove_file(&Target).await;

				Ok(Value::Null)
			},
		}
	}

	#[cfg(not(target_os = "macos"))]
	{
		let _ = Args;

		Ok(Value::Null)
	}
}

/// `nativeHost:getScreenshot(rect?, options?)`.
pub async fn Get_Screenshot(Arguments:&[Value]) -> Result<Value, String> {
	let mut Args:Vec<String> = vec!["-x".into(), "-t".into(), "png".into()];

	if let Some(Rect) = Arguments.first().and_then(|Each| Each.as_object()) {
		let Number = |Key:&str| -> f64 {
			Rect.get(Key).and_then(Value::as_f64).unwrap_or(0.0)
		};

		let (X, Y, Width, Height) = (
			Number("x"),
			Number("y"),
			Number("width"),
			Number("height"),
		);

		if Width > 0.0 && Height > 0.0 {
			Args.push("-R".into());

			Args.push(format!(
				"{},{},{},{}",
				X as i64, Y as i64, Width as i64, Height as i64
			));
		}
	}

	Capture(Args).await
}

/// `nativeHost:captureAppWindow(window, options?)`.
pub async fn Capture_App_Window(Arguments:&[Value]) -> Result<Value, String> {
	let ID = Arguments
		.first()
		.and_then(|Each| Each.get("id"))
		.and_then(Value::as_u64);

	match ID {
		Some(ID) => {
			Capture(vec![
				"-x".into(),
				"-l".into(),
				ID.to_string(),
				"-t".into(),
				"png".into(),
			])
			.await
		},

		None => Ok(Value::Null),
	}
}
