//! # CreateEffectForRequest::MainThread::Families::MainThreadLanguageModels::SettingsSearch::ReverseRequestCancellable: cancellable reverse request

/// Sends one reverse request that can be aborted by `CancelSignal`. On cancel
/// Vine returns `RequestCanceled` and sends `CancelOperation` for the wire
/// request id, which fires the request-scoped `CancellationTokenStub` Cocoon
/// passed to the ext host.
pub(in super::super) async fn Fn(
	run_time:&Arc<ApplicationRunTime>,

	Method:&str,

	Parameters:Value,

	Timeout:u64,

	CancelSignal:watch::Receiver<bool>,
) -> Result<Value, String> {

	let _ = run_time;

	Vine::Client::Dispatch::SendRequest::Cancellable::Fn(
		"cocoon-main",

		Method.to_string(),

		Parameters,

		Timeout,

		CancelSignal,
	)
	.await
	.map_err(|Error| format!("{}: {:?}", Method, Error))
}

use std::sync::Arc;

use serde_json::Value;

use tokio::sync::watch;

use crate::RunTime::ApplicationRunTime::RunTimeApplicationRunTime as ApplicationRunTime;
