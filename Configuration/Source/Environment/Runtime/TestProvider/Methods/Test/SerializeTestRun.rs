//! # LibraryMountain::Environment::Runtime::TestProvider::Methods::Test::SerializeTestRun: builds the vanilla `ISerializedTestResults` shape from the stored run record and test-item registry

impl MountainEnvironment {
	/// Builds the vanilla `ISerializedTestResults` shape from the real stored
	/// run record and test-item registry so the extension host's
	/// `$publishTestResults` sees actual results, including the stored
	/// per-task/per-test messages, per-task output buffers and per-task
	/// `hasCoverage` flags.
	pub(crate) fn SerializeTestRun(&self, RunID: &str, Run: &Value) -> Value {
		let State = &self.ApplicationState.Feature.MainThread.Testing;

		let ControllerID = Run
			.get("controllerID")
			.and_then(Value::as_str)
			.unwrap_or("")
			.to_string();

		let ResultsMap = Run.get("results").and_then(Value::as_object);

		let mut TaskIDs: Vec<String> = Vec::new();

		if let Some(Tasks) = Run.get("tasks").and_then(Value::as_object) {
			for (Key, Task) in Tasks {
				let TaskID = Task
					.get("id")
					.and_then(Value::as_str)
					.filter(|Text| !Text.is_empty())
					.unwrap_or(Key.as_str())
					.to_string();

				if !TaskIDs.contains(&TaskID) {
					TaskIDs.push(TaskID);
				}
			}
		}

		if let Some(Map) = ResultsMap {
			for Result in Map.values() {
				let TaskID = Result
					.get("taskId")
					.and_then(Value::as_str)
					.filter(|Text| !Text.is_empty())
					.unwrap_or("run")
					.to_string();

				if !TaskIDs.contains(&TaskID) {
					TaskIDs.push(TaskID);
				}
			}
		}

		if TaskIDs.is_empty() {
			TaskIDs.push("run".to_string());
		}

		// Per-task coverage: `$appendCoverage(runId, taskId, coverage)` stores
		// `{ coverage, taskId }` entries; a task has coverage when at least one
		// stored entry names it (vanilla `hasCoverage: !!t.coverage.get()`).
		let mut CoveredTasks: BBTreeSet<String> = BBTreeSet::new();

		if let Some(Entries) = State
			.Coverage
			.Get(RunID)
			.and_then(|Coverage| Coverage.as_array().cloned())
		{
			for Entry in &Entries {
				let TaskID =
					Entry.get("taskId").map(TaskIDOf).unwrap_or_default();

				let TaskID =
					if TaskID.is_empty() { "run".to_string() } else { TaskID };

				CoveredTasks.insert(TaskID);
			}
		}

		// Real output buffers per task from `$appendOutputToRun` /
		// `applyTestRunUpdates` output entries.
		let mut OutputIndex: BBTreeMap<String, Vec<Value>> = BBTreeMap::new();

		if let Some(Entries) = State
			.Outputs
			.Get(RunID)
			.and_then(|Outputs| Outputs.as_array().cloned())
		{
			for Entry in Entries {
				let TaskID =
					Entry.get("taskId").map(TaskIDOf).unwrap_or_default();

				let TaskID =
					if TaskID.is_empty() { "run".to_string() } else { TaskID };

				OutputIndex.entry(TaskID).or_default().push(json!({
					"location": Entry.get("location").cloned().unwrap_or(Value::Null),
					"output": Entry.get("output").cloned().unwrap_or(Value::Null),
					"testID": Entry
						.get("testID")
						.or_else(|| Entry.get("testId"))
						.cloned()
						.unwrap_or(Value::Null),
				}));
			}
		}

		// Real per-test messages per task from `$appendTestMessagesInRun` /
		// `applyTestRunUpdates` message entries, keyed by `(taskId, testID)`.
		let mut MessageIndex: BBTreeMap<(String, String), Vec<Value>> =
			BBTreeMap::new();

		if let Some(Entries) = State
			.Messages
			.Get(RunID)
			.and_then(|Messages| Messages.as_array().cloned())
		{
			for Entry in Entries {
				let TaskID =
					Entry.get("taskId").map(TaskIDOf).unwrap_or_default();

				let TaskID =
					if TaskID.is_empty() { "run".to_string() } else { TaskID };

				let TestID = Entry
					.get("testID")
					.or_else(|| Entry.get("testId"))
					.and_then(Value::as_str)
					.unwrap_or("")
					.to_string();

				let Some(List) =
					Entry.get("messages").and_then(Value::as_array)
				else {
					continue;
				};

				if TestID.is_empty() {
					continue;
				}

				MessageIndex
					.entry((TaskID, TestID))
					.or_default()
					.extend(List.iter().cloned());
			}
		}

		// A finished task is removed from `Run.tasks` by
		// `finishedTestRunTask`, but its coverage/output/messages remain
		// stored under the task id; keep a serialized task row for those ids
		// so their per-task data is not dropped.
		for TaskID in CoveredTasks.iter() {
			if !TaskIDs.contains(TaskID) {
				TaskIDs.push(TaskID.clone());
			}
		}

		for TaskID in OutputIndex.keys() {
			if !TaskIDs.contains(TaskID) {
				TaskIDs.push(TaskID.clone());
			}
		}

		for (TaskID, _) in MessageIndex.keys() {
			if !TaskIDs.contains(TaskID) {
				TaskIDs.push(TaskID.clone());
			}
		}

		let Tasks: Vec<Value> = TaskIDs
			.iter()
			.map(|TaskID| {
				let Stored = Run
					.get("tasks")
					.and_then(|Tasks| Tasks.get(TaskID.as_str()))
					.cloned()
					.unwrap_or(Value::Null);

				json!({
					"ctrlId": ControllerID,
					"hasCoverage": CoveredTasks.contains(TaskID.as_str()),
					"id": TaskID,
					"name": Stored
						.get("name")
						.and_then(Value::as_str)
						.unwrap_or(TaskID.as_str()),
					"output": OutputIndex
						.get(TaskID)
						.cloned()
						.unwrap_or_default(),
				})
			})
			.collect();

		let mut Items: Vec<Value> = Vec::new();

		if let Some(Map) = ResultsMap {
			for (TestID, Result) in Map {
				let StateValue =
					Result.get("state").and_then(Value::as_u64).unwrap_or(0);

				let ResultTaskID = Result
					.get("taskId")
					.and_then(Value::as_str)
					.filter(|Text| !Text.is_empty())
					.unwrap_or("run")
					.to_string();

				let TaskStates: Vec<Value> = TaskIDs
					.iter()
					.map(|TaskID| {
						let TaskMessages = MessageIndex
							.get(&(TaskID.clone(), TestID.clone()))
							.cloned()
							.unwrap_or_default();

						if *TaskID == ResultTaskID {
							json!({
								"duration": Result
									.get("duration")
									.cloned()
									.unwrap_or(Value::Null),
								"messages": TaskMessages,
								"state": StateValue,
							})
						} else {
							json!({
								"duration": Value::Null,
								"messages": TaskMessages,
								"state": 0,
							})
						}
					})
					.collect();

				let StoredItem = State.Items.Get(TestID).unwrap_or(Value::Null);

				let Label = StoredItem
					.get("label")
					.and_then(Value::as_str)
					.or_else(|| Result.get("label").and_then(Value::as_str))
					.or_else(|| Result.get("name").and_then(Value::as_str))
					.or_else(|| Result.get("fullName").and_then(Value::as_str))
					.unwrap_or(TestID.as_str())
					.to_string();

				Items.push(json!({
					"computedState": StateValue,
					"expand": 0,
					"item": {
						"busy": StoredItem
							.get("busy")
							.and_then(Value::as_bool)
							.unwrap_or(false),
						"children": Value::Null,
						"description": StoredItem
							.get("description")
							.cloned()
							.unwrap_or(Value::Null),
						"error": StoredItem
							.get("error")
							.cloned()
							.unwrap_or(Value::Null),
						"extId": TestID,
						"label": Label,
						"range": StoredItem
							.get("range")
							.cloned()
							.unwrap_or(Value::Null),
						"sortText": StoredItem
							.get("sortText")
							.cloned()
							.unwrap_or(Value::Null),
						"tags": StoredItem
							.get("tags")
							.cloned()
							.unwrap_or_else(|| json!([])),
						"uri": StoredItem
							.get("uri")
							.or_else(|| StoredItem.get("resource"))
							.cloned()
							.unwrap_or(Value::Null),
					},
					"ownComputedState": StateValue,
					"tasks": TaskStates,
				}));
			}
		}

		let CompletedAt =
			Run.get("finishedAt").and_then(Value::as_u64).unwrap_or(0);

		let Request = Run.get("request").cloned().unwrap_or_else(|| {
			let Include =
				Run.get("include").cloned().unwrap_or_else(|| json!([]));

			let Exclude =
				Run.get("exclude").cloned().unwrap_or_else(|| json!([]));

			let ProfileValue = Run
				.get("profileId")
				.or_else(|| Run.get("profileID"))
				.cloned()
				.unwrap_or(Value::Null);

			let ProfileNumber = ProfileValue
				.as_u64()
				.or_else(|| {
					ProfileValue
						.as_str()
						.and_then(|Text| Text.parse::<u64>().ok())
				})
				.map(Value::from)
				.unwrap_or(ProfileValue);

			json!({
				"continuous": Run
					.get("continuous")
					.cloned()
					.unwrap_or_else(|| json!(false)),
				"exclude": Exclude,
				"group": Run.get("group").cloned().unwrap_or_else(|| json!(2)),
				"preserveFocus": Run
					.get("preserveFocus")
					.cloned()
					.unwrap_or_else(|| json!(true)),
				"targets": [{
					"controllerId": ControllerID,
					"profileId": ProfileNumber,
					"testIds": Include,
				}],
			})
		});

		json!({
			"completedAt": CompletedAt,
			"id": RunID,
			"items": Items,
			"name": Run
				.get("name")
				.or_else(|| Run.get("label"))
				.and_then(Value::as_str)
				.unwrap_or("Test run"),
			"request": Request,
			"tasks": Tasks,
		})
	}
}

use std::sync::Arc;

use Common::{
	Environment::Requires::EnvironmentRequires as _,
	Error::Common as Error_Common,
	IPC::{DTO::Target, Provider::IPCProviderTrait as _, SkyEvent},
	Testing,
	Testing::QualityTesting as _,
};
use async_trait::async_trait;
use serde_json::{Value, json};
use tauri::{Emitter, Manager};
use bbtree::unsync::{BBTreeMap, BBTreeSet};

use super::super::super::{
	super::super::MountainEnvironment::{
		MountainEnvironment,
		SubscriptionProvider,
	},
	Helpers::TaskIDOf::Fn as TaskIDOf,
};
use crate::{
	RunTime::ApplicationRunTime::RunTimeApplicationRunTime as ApplicationRunTime,
	dev_log,
};
