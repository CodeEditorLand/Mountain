//! # Mountain::Track::Effect::CreateEffectForRequest::Task: task methods
//!
//! ## Contract
//!
//! - `Matches(&str) -> bool`: returns true for `Task.Fetch`, `Task.Execute`,
//!   `Task.Terminate` and `terminate_task`.
//! - `CreateEffect<R: Runtime>(&str, Value) -> Option<Result<MappedEffect,
//!   String>>`: builds the effect for a matched method and returns `None`
//!   otherwise.
//! - `Task.Fetch` proxies `fetchTasks` (5000 ms), `Task.Execute` proxies
//!   `executeTask` (30000 ms) and `Task.Terminate`/`terminate_task` proxy
//!   `terminateTask` (5000 ms) to `ExtHostTaskService`.
//! - Refuses a method outside that set by returning `None` (mechanism: `match`
//!   in `Matches` and `CreateEffect`).
//! - Refuses an extension-host error by logging a warning and returning `[]`
//!   for `Task.Fetch` or `null` for the other methods (mechanism: `or_else` on
//!   the proxy `Result`).
//!
//! ## Limits
//!
//! - Does not surface proxy timeouts or sidecar errors to the caller.
//! - Does not validate the filter, task or execution payloads.
//!
//! Cohesive mechanism: `Matches` and `CreateEffect` form one `Try!` domain
//! arm.

/// Returns whether `MethodName` is one of the task methods.
pub fn Matches(MethodName:&str) -> bool {

	match MethodName {
		"Task.Fetch" | "Task.Execute" | "terminate_task" | "Task.Terminate" => {
			true
		},

		_ => false,
	}
}

use Common::IPC::DTO::Target;

use serde_json::{Value, json};

use tauri::Runtime;

use crate::{
	Track::Effect::{
		CreateEffectForRequest::Utilities::{
			Params::ValAt,
			Proxy::ProxyCocoon,
		},
		MappedEffectType::MappedEffect,
	},
	dev_log,
};

/// Builds the effect for a task method, or returns `None` when `MethodName`
/// is not matched.
///
/// The returned effect resolves to the proxied result or a fallback value.
pub fn CreateEffect<R:Runtime>(
	MethodName:&str,

	Parameters:Value,
) -> Option<Result<MappedEffect, String>> {

	match MethodName {
		"Task.Fetch" => {
			effect!(run_time, {
				let filter = ValAt(&Parameters, 0);

				ProxyCocoon(
					&run_time,

					Target::Enum::ExtHostTaskService,

					"fetchTasks",

					json!([filter]),

					5000,
				)
				.await
				.or_else(|error| {
					dev_log!(
						"ipc",

						"warn: [Task.Fetch] extension did not answer ({:?}); \
						 returning []",
						error
					);

					Ok(json!([]))
				})
			})
		},

		"Task.Execute" => {
			effect!(run_time, {
				let task = ValAt(&Parameters, 0);

				ProxyCocoon(
					&run_time,

					Target::Enum::ExtHostTaskService,

					"executeTask",

					json!([task]),

					30000,
				)
				.await
				.or_else(|error| {
					dev_log!(
						"ipc",

						"warn: [Task.Execute] extension did not answer \
						 ({:?}); returning null",
						error
					);

					Store::Discard::Ack(Store::Discard::Reason::New(
						"Effect:Task",
					))
				})
			})
		},

		// Cocoon's `Tasks/Namespace.ts:104` sends `terminate_task` when an
		// extension calls `vscode.tasks.executeTask(...).terminate()` on
		// the returned TaskExecution. Forward to the extension host so the
		// task provider can stop the underlying process. Treated as
		// best-effort: a missing/dead task provider should not throw,
		// since the task may have already exited.
		"terminate_task" | "Task.Terminate" => {
			effect!(run_time, {
				let execution = ValAt(&Parameters, 0);

				ProxyCocoon(
					&run_time,

					Target::Enum::ExtHostTaskService,

					"terminateTask",

					json!([execution]),

					5000,
				)
				.await
				.or_else(|error| {
					dev_log!(
						"ipc",

						"warn: [Task.Terminate] extension did not answer \
						 ({:?}); treating as no-op",
						error
					);

					Store::Discard::Ack(Store::Discard::Reason::New(
						"Effect:Task",
					))
				})
			})
		},

		_ => None,
	}
}
