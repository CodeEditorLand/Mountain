//! # CreateEffectForRequest::MainThread::Families::MainThreadNotebooks::Kernel::PullKernelSourceActions: kernel source-action pull

/// Pulls the kernel source actions for one provider handle through
/// `ExtHostNotebookKernels$provideKernelSourceActions` and stores them under
/// `Notebooks.KernelSourceActions[handle]`.
pub(in super::super) async fn Fn(
	run_time:&Arc<ApplicationRunTime>,

	Handle:&str,
) -> Vec<Value> {

	let State =
		&run_time.Environment.ApplicationState.Feature.MainThread.Notebooks;

	let Answer = ReverseRequest(
		run_time,

		"ExtHostNotebookKernels$provideKernelSourceActions",

		json!([HandleValue(Handle)]),

		5000,
	)
	.await
	.unwrap_or_else(|_| json!([]));

	let Actions = Answer
		.as_array()
		.cloned()
		.or_else(|| Answer.get("value").and_then(Value::as_array).cloned())
		.unwrap_or_default();

	crate::MainThreadWrite!(
		State.KernelSourceActions,

		Insert(
			Handle.to_string(),

			json!({
				"actions": Actions,
				"handle": HandleValue(Handle),
				"updatedAt": NowMillis(),
			}),
		)
	);

	Actions
}

use std::sync::Arc;

use serde_json::{Value, json};

use crate::RunTime::ApplicationRunTime::RunTimeApplicationRunTime as ApplicationRunTime;

use super::super::super::super::Utilities::{
	HandleValue::Fn as HandleValue,
	NowMillis::Fn as NowMillis,
	ReverseRequest::Fn as ReverseRequest,
};
