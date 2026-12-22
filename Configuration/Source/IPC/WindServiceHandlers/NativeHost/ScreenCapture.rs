//! # LibraryMountain::IPC::WindServiceHandlers::NativeHost::ScreenCapture: captures the screen or a window
//!
//! ## Contract
//!
//! - `Get_Screenshot(Arguments) -> Result<Value, String>`: on macOS runs
//!   `screencapture -x -t png` with `-R x,y,w,h` when argument 0 carries a
//!   positive `width`/`height`, and returns the PNG as a JSON array of `u8`.
//! - `Capture_App_Window(Arguments) -> Result<Value, String>`: on macOS runs
//!   `screencapture -x -l <id> -t png` for argument 0's `id` and returns the
//!   PNG as a JSON array of `u8`.
//! - `MUST` answer `null` for a non-macOS host, a missing window id, a failed
//!   capture or an unreadable target file (mechanism: `#[cfg]` arm, `match`
//!   arms and `Ok(Value::Null)`).
//! - `MUST` ignore a rectangle with zero width or height and capture the full
//!   screen (mechanism: `if Width > 0.0 && Height > 0.0`).
//!
//! ## Limits
//!
//! - Does not report capture errors; failures are indistinguishable from a
//!   missing window id.
//! - Uses a single temp path keyed only by process id, so concurrent captures
//!   in one process share it.
//! - `options` in either argument is ignored.
//!
//! Cohesive mechanism: both public handlers share the private `Capture`
//! helper that builds the temp path and runs `screencapture`.

use serde_json::{Value, json};

/// Run `screencapture` with `Args` plus a temporary target and read the PNG.
async fn Capture(mut Args:Vec<String>) -> Result<Value, String> {

	#[cfg(target_os = "macos")]
	{
		let Target = std::env::temp_dir()
			.join(format!("land-screenshot-{}.png", std::process::id()));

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

						Store::Discard::Ack(Store::Discard::Reason::New(
							"NativeHost:ScreenCapture",
						))
					},
				}
			},

			_ => {
				let _ = tokio::fs::remove_file(&Target).await;

				Store::Discard::Ack(Store::Discard::Reason::New(
					"NativeHost:ScreenCapture",
				))
			},
		}
	}

	#[cfg(not(target_os = "macos"))]
	{
		let _ = Args;

		Store::Discard::Ack(Store::Discard::Reason::New(
			"NativeHost:ScreenCapture",
		))
	}
}

/// Captures the full screen or argument-0 rectangle and returns PNG bytes.
///
/// Always returns `Ok`; failures and non-macOS hosts answer `null`.
pub async fn Get_Screenshot(Arguments:&[Value]) -> Result<Value, String> {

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

	Capture(Args).await
}

/// Captures the app window named by argument-0 `id` and returns PNG bytes.
///
/// Always returns `Ok`; a missing id, failure or non-macOS host answers `null`.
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

		None => {
			Store::Discard::Ack(Store::Discard::Reason::New(
				"NativeHost:ScreenCapture",
			))
		},
	}
}
