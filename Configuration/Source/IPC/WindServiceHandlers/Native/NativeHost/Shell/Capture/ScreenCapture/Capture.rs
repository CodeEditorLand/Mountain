//! # LibraryMountain::IPC::WindServiceHandlers::Native::NativeHost::Shell::Capture::ScreenCapture::Capture::Fn: Capture

/// Run `screencapture` with `Args` plus a temporary target and read the PNG.
pub(super) async fn Fn(mut Args: Vec<String>) -> Result<Value, String> {
	#[cfg(target_os = "macos")]
	{
		let Target = std::env::temp_dir()
			.join(format!("land-screenshot-{}.png", std::process::id()));

		Args.push(Target.to_string_lossy().to_string());

		let Status = Hosted::Process::Run::Await(
			&Hosted::Process::Specification::Specification::New("screencapture")
				.With_Arguments(Args),
			&Hosted::Process::Cancellation::New(),
		)
		.await;

		match Status {
			Ok(Status) if Status.Success => {
				match tokio::fs::read(&Target).await {
					Ok(Bytes) => {
						let _ = tokio::fs::remove_file(&Target).await;

						Ok(json!(Bytes))
					},

					Err(_) => {
						let _ = tokio::fs::remove_file(&Target).await;

						Store::Foundation::Discard::Ack::Fn(
							Store::Foundation::Discard::Reason::DiscardReasonRow::New(
								"NativeHost:ScreenCapture",
							),
						)
					},
				}
			},

			_ => {
				let _ = tokio::fs::remove_file(&Target).await;

				Store::Foundation::Discard::Ack::Fn(
					Store::Foundation::Discard::Reason::DiscardReasonRow::New(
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
			Store::Foundation::Discard::Reason::DiscardReasonRow::New(
				"NativeHost:ScreenCapture",
			),
		)
	}
}

use serde_json::{Value, json};
