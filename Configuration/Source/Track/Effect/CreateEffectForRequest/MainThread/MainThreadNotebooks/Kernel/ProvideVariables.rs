//! # CreateEffectForRequest::MainThread::Families::MainThreadNotebooks::Kernel::ProvideVariables: notebook variable entry point

/// Public entry point for Sky: pulls notebook variables for `Handle`.
pub async fn Fn(
	run_time:&Arc<ApplicationRunTime>,

	Handle:&str,

	RequestID:&str,

	NotebookURI:Value,

	ParentID:Value,

	Kind:&str,

	Start:u64,
) -> Result<Value, String> {

	Ok(json!(
		super::PullKernelVariables::Fn(
			run_time,

			Handle,

			RequestID,

			&NotebookURI,

			ParentID,

			Kind,

			Start,
		)
		.await
	))
}

use std::sync::Arc;

use serde_json::{Value, json};

use crate::RunTime::ApplicationRunTime::RunTimeApplicationRunTime as ApplicationRunTime;
