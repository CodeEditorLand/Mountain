//! # Providers::TaskProvider: store and remove extHost task provider handles
//!
//! ## Contract
//!
//! - `Fn(<RequestID>, <Method>, <Params>, <Environment>) ->
//!   Response<GenericResponse>`: reads the extHost provider `handle` (first
//!   positional value or named `handle`) and the task `type` (second positional
//!   value or named `type`) from `registerTaskProvider` /
//!   `MainThreadTaskShape.registerTaskProvider`, stores them in
//!   `ApplicationState.Feature.Tasks.TaskProviders`, and removes the handle on
//!   `unregisterTaskProvider` / `MainThreadTaskShape.unregisterTaskProvider`.
//! - Replies `{ handle, success: true, type }` after every call.
//! - Refuses nothing: an unreadable handle is logged and acknowledged without
//!   storing anything (mechanism: `Option` check before mutating state).
//!
//! ## Limits
//!
//! - Does not validate the handle, type or extension identity.
//! - Does not reject a duplicate handle; a later registration replaces the
//!   earlier type.
//! - Does not notify Sky of the registration; the fetch/execute reverse routes
//!   read the registry directly.
//! - No direct Mountain sender calls the ext-host task callbacks
//!   `$resolveTask`, `$resolveVariables`, `$findExecutable` or
//!   `$jsonTasksSupported`: provider tasks are resolved through Cocoon's
//!   `ExtHostTask.$resolveTask` inside the execute-task route, and the
//!   workbench's own `MainThreadTask` calls the variable/executable helpers
//!   over the renderer/ext-host RPC. Mountain's local task resolver does not
//!   use them.

mod HandleOf;

/// Stores or removes the extHost task provider handle and acknowledges.
#[cfg(not(feature = "ReactorTasks"))]
pub fn Fn(
	RequestID:u64,

	Method:&str,

	Params:Value,

	Environment:&MountainEnvironment,
) -> Response<GenericResponse> {

	let Handle =
		HandleOf::Fn(super::super::Parameters::At::Fn(&Params, "handle", 0));

	let TaskType = super::super::Parameters::Text::Fn(&Params, "type", 1);

	let IsUnregister = Method.contains("unregister");

	if let Some(Handle) = Handle {
		if IsUnregister {
			Environment
				.ApplicationState
				.Feature
				.Tasks
				.UnregisterProvider(Handle);
		} else {
			Environment
				.ApplicationState
				.Feature
				.Tasks
				.RegisterProvider(Handle, &TaskType);
		}
	} else {
		dev_log!(
			"cocoon",

			"warn: [TaskProvider] '{}' carried no readable handle; ignoring",

			Method
		);
	}

	super::super::FileSystem::Ok::Fn(
		RequestID,

		&json!({
			"handle": Handle,
			"success": true,
			"type": TaskType,
		}),
	)
}

/// Stores or removes the extHost task provider handle and acknowledges.
///
/// # Reactor mode
///
/// Under `ReactorTasks` this is an `async fn`: it awaits the typed task
/// registry command before acknowledging.
#[cfg(feature = "ReactorTasks")]
pub async fn Fn(
	RequestID:u64,

	Method:&str,

	Params:Value,

	Environment:&MountainEnvironment,
) -> Response<GenericResponse> {

	let Handle =
		HandleOf::Fn(super::super::Parameters::At::Fn(&Params, "handle", 0));

	let TaskType = super::super::Parameters::Text::Fn(&Params, "type", 1);

	let IsUnregister = Method.contains("unregister");

	if let Some(Handle) = Handle {
		if IsUnregister {
			Environment
				.ApplicationState
				.Feature
				.Tasks
				.UnregisterProvider(Handle)
				.await;
		} else {
			Environment
				.ApplicationState
				.Feature
				.Tasks
				.RegisterProvider(Handle, &TaskType)
				.await;
		}
	} else {
		dev_log!(
			"cocoon",

			"warn: [TaskProvider] '{}' carried no readable handle; ignoring",

			Method
		);
	}

	super::super::FileSystem::Ok::Fn(
		RequestID,

		&json!({
			"handle": Handle,
			"success": true,
			"type": TaskType,
		}),
	)
}

use serde_json::{Value, json};

use tonic::Response;

use Vine::Generated::GenericResponse;

use crate::{Environment::MountainEnvironment::MountainEnvironment, dev_log};
