//! # LibraryMountain::Command::Bootstrap::Commands::CommandHelloWorld: hello-world command
//!
//! ## Contract
//!
//! - `Fn(ApplicationHandle, Window, RunTime, Argument) -> Pin<Box<dyn
//!   Future<Output = Result<Value, String>> + Send>>`: logs a greeting and
//!   returns `"Hello from Mountain's native command!"`.
//! - Refuses nothing: the command has no failure path (mechanism: infallible
//!   `Ok`).
//!
//! ## Limits
//!
//! - Ignores all four arguments.

/// A simple native command that logs a message and returns a greeting string.
pub(in crate::Command::Bootstrap) fn Fn(
	_ApplicationHandle: AppHandle<Wry>,

	_Window: WebviewWindow<Wry>,

	_RunTime: Arc<ApplicationRunTime>,

	_Argument: Value,
) -> Pin<Box<dyn Future<Output = Result<Value, String>> + Send>> {
	Box::pin(async move {
		dev_log!("commands", "[Native Command] Hello from Mountain!");

		Ok(json!("Hello from Mountain's native command!"))
	})
}

use std::{future::Future, pin::Pin, sync::Arc};

use serde_json::{Value, json};
use tauri::{AppHandle, WebviewWindow, Wry};

use crate::{
	RunTime::ApplicationRunTime::RunTimeApplicationRunTime as ApplicationRunTime,
	dev_log,
};
