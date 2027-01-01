//! # CreateEffectForRequest::MainThread::Families::MainThreadNotebooks::Kernel::ProvideKernelSourceActions: kernel source-action entry point

/// Public entry point for Sky: pulls kernel source actions for `Handle`.
pub async fn Fn(
	run_time: &Arc<ApplicationRunTime>,

	Handle: &str,
) -> Result<Value, String> {
	Ok(json!(super::PullKernelSourceActions::Fn(run_time, Handle).await))
}

use std::sync::Arc;

use serde_json::{Value, json};

use crate::RunTime::ApplicationRunTime::RunTimeApplicationRunTime as ApplicationRunTime;
