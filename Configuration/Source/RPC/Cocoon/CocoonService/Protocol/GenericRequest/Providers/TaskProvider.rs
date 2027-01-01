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
//! - No Mountain sender calls the ext-host task callbacks `$resolveTask`,
//!   `$resolveVariables`, `$findExecutable` or `$jsonTasksSupported`: the
//!   stock workbench `MainThreadTask` owns them on the native raw path, Sky's
//!   non-native task bridge sends `$resolveVariables`/`$findExecutable`
//!   through Cocoon's dynamic `cocoon:request` bridge, and Mountain's
//!   `tasks:*` wire family is forwarded to the Node tier with no native task
//!   resolver. Provider registration here feeds the handle bookkeeping only.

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
