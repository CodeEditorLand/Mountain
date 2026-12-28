//! # CreateEffectForRequest::MainThread::Families::MainThreadServices::Support::Power::NotifySpeedLimit: speed-limit notifier

/// Sends `ExtHostPower$onDidChangeSpeedLimit(limit)` to the extension host.
///
/// No platform signal for CPU speed limits is available to this module, so the
/// sender is exposed for a future native probe; see the module limits.
pub async fn Fn(Limit:f64) {

	#[cfg(feature = "ReactorBestEffort")]
	{
		crate::IPC::WindServiceHandlers::Shared::Utilities::ReactorNotify::Notify(
			"cocoon-main",

			&("ExtHostPower$onDidChangeSpeedLimit".to_string()),

			json!([Limit]),
		);
	}

	#[cfg(not(feature = "ReactorBestEffort"))]
	{
		match crate::Vine::Client::Dispatch::SendNotification::Fn(
			"cocoon-main".to_string(),

			"ExtHostPower$onDidChangeSpeedLimit".to_string(),

			json!([Limit]),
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
