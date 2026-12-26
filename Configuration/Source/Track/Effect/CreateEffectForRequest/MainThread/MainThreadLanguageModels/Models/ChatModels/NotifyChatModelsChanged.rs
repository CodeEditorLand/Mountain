//! # CreateEffectForRequest::MainThread::Families::MainThreadLanguageModels::Models::ChatModels::NotifyChatModelsChanged: chat model-list change notification

/// Notifies the ext host that the chat model list may have changed.
///
/// `ExtHostChatProvider$onChatModelsChange` is a manifest notification, not a
/// provider request. With `ReactorProviders` and `ReactorBestEffort` compiled
/// it is submitted verbatim to the bounded best-effort notification proactor
/// (counted/retried delivery); a non-accepted outcome is logged. Otherwise the
/// direct `SendNotification` route is kept and a failure is logged instead of
/// being discarded.
pub(in super::super::super) async fn Fn() {

	let Wire = "ExtHostChatProvider$onChatModelsChange";

	let Payload = Value::Null;

	#[cfg(all(feature = "ReactorProviders", feature = "ReactorBestEffort"))]
	{
		let Submitted =
			crate::Environment::Language::ReactorProviders::Protocols::Notify_Best_Effort(
				Wire, Payload,
			);

		if let Some(Detail) =
			crate::Environment::Language::ReactorProviders::Protocols::Notify_Detail(
				&Submitted,
			)

		{
			crate::dev_log!(
				"cocoon",

				"warn: [MainThreadLanguageModels] {} notification not \
				 accepted: {}",
				Wire,

				Detail
			);
		}
	}

	#[cfg(not(all(
		feature = "ReactorProviders",
		feature = "ReactorBestEffort"
	)))]
	{
		if let Err(Error) = crate::Vine::Client::Dispatch::SendNotification::Fn(
			"cocoon-main".to_string(),
			Wire.to_string(),
			Payload,
		)
		.await
		{
			crate::dev_log!(
				"cocoon",
				"warn: [MainThreadLanguageModels] {} notification failed: \
				 {:?}",
				Wire,
				Error
			);
		}
	}
}

use serde_json::Value;
