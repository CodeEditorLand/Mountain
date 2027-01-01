//! # CreateEffectForRequest::MainThread::Utilities::ReverseRequest: non-cancellable reverse request

/// Sends one reverse request to the extension host with a raw ext-host method
/// name (`ExtHostEmbeddings$provideEmbeddings`, ...) and returns its reply.
pub async fn Fn(
	run_time: &Arc<ApplicationRunTime>,

	Method: &str,

	Parameters: Value,

	Timeout: u64,
) -> Result<Value, String> {
	let _ = run_time;

	Vine::Client::Dispatch::SendRequest::Fn(
		"cocoon-main",
		Method.to_string(),
		Parameters,
		Timeout,
	)
	.await
	.map_err(|Error| format!("{}: {:?}", Method, Error))
}

use std::sync::Arc;

use serde_json::Value;

use crate::RunTime::ApplicationRunTime::RunTimeApplicationRunTime as ApplicationRunTime;
