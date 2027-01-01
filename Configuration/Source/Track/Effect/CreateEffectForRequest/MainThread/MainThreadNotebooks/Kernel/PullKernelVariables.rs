//! # CreateEffectForRequest::MainThread::Families::MainThreadNotebooks::Kernel::PullKernelVariables: kernel variable pull

/// Pulls notebook variables for one kernel through
/// `ExtHostNotebookKernels$provideVariables`; each variable arrives back
/// through `receiveVariable` and is appended to
/// `Notebooks.Variables[requestId]`.
pub(in super::super) async fn Fn(
	run_time:&Arc<ApplicationRunTime>,

	Handle:&str,

	RequestID:&str,

	NotebookURI:&Value,

	ParentID:Value,

	Kind:&str,

	Start:u64,
) -> Vec<Value> {

	let State =
		&run_time.Environment.ApplicationState.Feature.MainThread.Notebooks;

	crate::MainThreadWrite!(
		State.Variables,

		Insert(RequestID.to_string(), json!([]))
	);

	let _ = ReverseRequest(
		run_time,

		"ExtHostNotebookKernels$provideVariables",

		json!([
			HandleValue(Handle),

			RequestID,

			NotebookURI,

			ParentID,

			Kind,

			Start
		]),

		15000,
	)
	.await;

	State
		.Variables
		.Get(RequestID)
		.and_then(|Stored| Stored.as_array().cloned())
		.unwrap_or_default()
}

use std::sync::Arc;

use serde_json::{Value, json};

use crate::RunTime::ApplicationRunTime::RunTimeApplicationRunTime as ApplicationRunTime;

use super::super::super::super::Utilities::{
	HandleValue::Fn as HandleValue,
	ReverseRequest::Fn as ReverseRequest,
};
