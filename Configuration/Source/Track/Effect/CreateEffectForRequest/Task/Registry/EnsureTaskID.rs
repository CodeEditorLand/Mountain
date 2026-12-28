//! # LibraryMountain::Track::Effect::CreateEffectForRequest::Task::Registry::EnsureTaskID: stable task id assigner
//!
//! ## Contract
//!
//! - `Fn(&RunTime, &mut Value) -> u64`: assigns (or reuses) a stable run id and
//!   `_id` for a task DTO, storing it in the task registry.
//!
//! ## Limits
//!
//! - Reuses an earlier id for the same task signature; does not validate the
//!   DTO.

/// Assigns (or reuses) a stable run id and `_id` for a task DTO, storing it in
/// the task registry.
#[cfg(not(feature = "ReactorTasks"))]
pub(in crate::Track::Effect::CreateEffectForRequest::Domains::Workspace::Task) fn Fn(
	RunTime:&crate::RunTime::ApplicationRunTime::Struct,

	Task:&mut Value,
) -> u64 {

	let State = &RunTime.Environment.ApplicationState.Feature.Tasks;

	let Signature = super::TaskSignature::Fn(Task);

	let ID = super::super::Commands::ExecutionID::Fn(Task)
		.or_else(|| State.TaskIDForSignature(&Signature))
		.unwrap_or_else(|| {
			let ID = State.NextID();

			State.RememberTaskSignature(Signature.clone(), ID);

			ID
		});

	if let Some(Object) = Task.as_object_mut() {
		Object.insert(
			"_id".to_string(),

			json!(super::super::Commands::TaskEventID::Fn(ID)),
		);
	}

	State.StoreTask(ID, Task.clone());

	ID
}

/// Assigns (or reuses) a stable run id and `_id` for a task DTO, storing it in
/// the task registry.
///
/// # Reactor mode
///
/// Under `ReactorTasks` this is an `async fn`: the id allocation, signature
/// memory and definition store await typed task reactor commands.
#[cfg(feature = "ReactorTasks")]
pub(in crate::Track::Effect::CreateEffectForRequest::Domains::Workspace::Task) async fn Fn(
	RunTime:&crate::RunTime::ApplicationRunTime::Struct,

	Task:&mut Value,
) -> u64 {

	let State = &RunTime.Environment.ApplicationState.Feature.Tasks;

	let Signature = super::TaskSignature::Fn(Task);

	let ID = match super::super::Commands::ExecutionID::Fn(Task)
		.or_else(|| State.TaskIDForSignature(&Signature))

	{
		Some(ID) => ID,

		None => {
			let ID = State.NextID().await;

			State.RememberTaskSignature(Signature.clone(), ID).await;

			ID
		},
	};

	if let Some(Object) = Task.as_object_mut() {
		Object.insert(
			"_id".to_string(),

			json!(super::super::Commands::TaskEventID::Fn(ID)),
		);
	}

	State.StoreTask(ID, Task.clone()).await;

	ID
}

use serde_json::{Value, json};
