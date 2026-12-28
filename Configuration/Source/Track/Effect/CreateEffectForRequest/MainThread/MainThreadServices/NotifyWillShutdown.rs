//! # CreateEffectForRequest::MainThread::Families::MainThreadServices::NotifyWillShutdown: will-shutdown notifier

/// Sends `ExtHostPower$onWillShutdown()` to the extension host. Called from
/// Mountain's graceful-shutdown path (`Entry::Run`).
pub async fn Fn() {

	#[cfg(feature = "ReactorBestEffort")]
	{
		crate::IPC::WindServiceHandlers::Shared::Utilities::ReactorNotify::Notify(
			"cocoon-main",

			&("ExtHostPower$onWillShutdown".to_string()),

			json!([]),
		);
	}

	#[cfg(not(feature = "ReactorBestEffort"))]
	{
		match crate::Vine::Client::Dispatch::SendNotification::Fn(
			"cocoon-main".to_string(),

			"ExtHostPower$onWillShutdown".to_string(),

			json!([]),
		)
		.await
		{
			Ok(()) => {},

			Err(Error) => {
				crate::dev_log!(
					"ipc",

					"warn: [SkyEmit] Cocoon notification failed: {:?}",

					Error
				);
			},
		}
	}
}

use serde_json::json;
