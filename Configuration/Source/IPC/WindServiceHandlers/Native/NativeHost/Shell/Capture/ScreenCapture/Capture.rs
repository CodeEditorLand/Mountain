//! # LibraryMountain::IPC::WindServiceHandlers::Native::NativeHost::Shell::Capture::ScreenCapture::Capture::Fn: Capture

/// Run `screencapture` with `Args` plus a temporary target and read the PNG.
pub(super) async fn Fn(mut Args:Vec<String>) -> Result<Value, String> {

	#[cfg(target_os = "macos")]
	{
		let Target = std::env::temp_dir()
			.join(format!("land-screenshot-{}.png", std::process::id()));

		Args.push(Target.to_string_lossy().to_string());

		let Status =
			crate::ProcessManagement::HiddenCommand::Tokio("screencapture")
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

						Store::Foundation::Discard::Ack::Fn(
							Store::Foundation::Discard::Reason::Struct::New(
								"NativeHost:ScreenCapture",
							),
						)
					},
				}
			},

			_ => {
				let _ = tokio::fs::remove_file(&Target).await;

				Store::Foundation::Discard::Ack::Fn(
					Store::Foundation::Discard::Reason::Struct::New(
						"NativeHost:ScreenCapture",
					),
				)
			},
		}
	}

	#[cfg(not(target_os = "macos"))]
	{
		let _ = Args;

		Store::Foundation::Discard::Ack::Fn(
			Store::Foundation::Discard::Reason::Struct::New(
				"NativeHost:ScreenCapture",
			),
		)
	}
}

use serde_json::{Value, json};
