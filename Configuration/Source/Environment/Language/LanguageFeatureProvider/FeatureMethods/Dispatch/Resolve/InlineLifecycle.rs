//! # LibraryMountain::Environment::Language::LanguageFeatureProvider::FeatureMethods::Dispatch::Resolve::InlineLifecycle: fn

/// Sends one inline-completion lifecycle notification to the extension host.
///
/// `$freeInlineCompletionsList` and the `$handleInlineCompletion*` handle
/// callbacks are notifications: the inline list is validated/released locally
/// and the sidecar call is fire-and-forget. They are not provider invocations
/// and stay on `SendLifecycleNotification` under `ReactorProviders`.
pub(crate) async fn Fn(Method:&str, Arguments:Vec<Value>) -> Value {

	let Handle =
		Arguments.first().and_then(Value::as_u64).map(|Value_| Value_ as u32);

	let Pid = Arguments.get(1).and_then(Value::as_u64);

	match (Method, Handle, Pid) {
		("$freeInlineCompletionsList", Some(Handle), Some(Pid)) => {
			Lifecycle::ReleaseInlineList(Handle, Pid);
		},

		(
			"$handleInlineCompletionDidShow"
			| "$handleInlineCompletionPartialAccept"
			| "$handleInlineCompletionEndOfLifetime"
			| "$handleInlineCompletionRejection",

			Some(Handle),

			Some(Pid),
		) => {
			if !Lifecycle::InlineListAlive(Handle, Pid) {
				dev_log!(
					"language",

					"warn: [Resolve] '{}' for unknown inline completion list handle={} pid={}",

					Method,

					Handle,

					Pid
				);
			}
		},

		_ => {},
	}

	SendLifecycleNotification::Fn(Method, json!(Arguments)).await;

	Value::Null
}

use Common::{
	Error::Common as Error_Common,
	LanguageFeature::DTO::{Position, ProviderType},
};

use serde_json::{Value, json};

use url::Url;

use crate::{Environment::LanguageFeatureProvider::Lifecycle, dev_log};

use super::SendLifecycleNotification;
