//! # LibraryMountain::ApplicationState::State::FeatureState::Runtime::Tasks::Reactor::TasksReactor: TasksReactor

use std::sync::Arc;

use ::Reactor::{
	Actor::{Outbox, Reactor},
	Latest,
};

use bbtree::BBTreeMap;

use serde_json::Value;

use super::{Command::Command, TasksSnapshot::TasksSnapshot};

use crate::ApplicationState::State::FeatureState::Runtime::Tasks::{
	MaxRetainedDefinitions::Const as MaxRetainedDefinitions,
	MaxRetainedExecutions::Const as MaxRetainedExecutions,
	MaxRetainedSignatures::Const as MaxRetainedSignatures,
};

/// Typed reactor that solely owns the task execution registry.
///
/// After start this actor is the only writer of the execution, definition,
/// provider and signature maps and the run-ID counter. `BBTreeMap` is not
/// `Clone`, so instead of mutating a shared map in place every write builds
/// fresh copies of the maps it changes, publishes them as an immutable
/// `Arc<TasksSnapshot>` and only then replies. Readers borrow that snapshot and
/// never observe a mutation in progress.
pub struct TasksReactor {

	/// Executions owned by this actor.
	ActiveExecutions:Arc<BBTreeMap<u64, Value>>,

	/// Task definitions owned by this actor.
	TaskDefinitions:Arc<BBTreeMap<u64, Value>>,

	/// Registered task providers owned by this actor.
	TaskProviders:Arc<BBTreeMap<u64, Value>>,

	/// Canonical task signatures owned by this actor.
	TaskSignatures:Arc<BBTreeMap<String, u64>>,

	/// Next run-ID owned by this actor.
	NextExecutionID:u64,

	/// Latest-value cell shared with the handle's snapshot readers.
	Snapshot:Latest<Arc<TasksSnapshot>>,
}

impl TasksReactor {

	/// Creates a reactor seeded from `Initial` and publishing snapshots to
	/// `Snapshot`.
	///
	/// The run-ID counter starts at 1, matching the default registry.
	pub fn new(
		Initial:Arc<TasksSnapshot>,

		Snapshot:Latest<Arc<TasksSnapshot>>,
	) -> Self {
		Self {
			ActiveExecutions:Arc::clone(&Initial.ActiveExecutions),

			TaskDefinitions:Arc::clone(&Initial.TaskDefinitions),

			TaskProviders:Arc::clone(&Initial.TaskProviders),

			TaskSignatures:Arc::clone(&Initial.TaskSignatures),

			NextExecutionID:1,

			Snapshot,
		}
	}

	/// Copies the current executions into a fresh map.
	fn CopyActiveExecutions(
		Source:&BBTreeMap<u64, Value>,
	) -> BBTreeMap<u64, Value> {
		let mut Copy = BBTreeMap::new();

		for (ID, Entry) in Source.range_cloned::<u64, _>(..) {
			let _ = Copy.insert(ID, Entry);
		}

		Copy
	}

	/// Copies the current task definitions into a fresh map.
	fn CopyTaskDefinitions(
		Source:&BBTreeMap<u64, Value>,
	) -> BBTreeMap<u64, Value> {
		let mut Copy = BBTreeMap::new();

		for (ID, Entry) in Source.range_cloned::<u64, _>(..) {
			let _ = Copy.insert(ID, Entry);
		}

		Copy
	}

	/// Copies the current task providers into a fresh map.
	fn CopyTaskProviders(
		Source:&BBTreeMap<u64, Value>,
	) -> BBTreeMap<u64, Value> {
		let mut Copy = BBTreeMap::new();

		for (Handle, Provider) in Source.range_cloned::<u64, _>(..) {
			let _ = Copy.insert(Handle, Provider);
		}

		Copy
	}

	/// Copies the current task signatures into a fresh map.
	fn CopyTaskSignatures(
		Source:&BBTreeMap<String, u64>,
	) -> BBTreeMap<String, u64> {
		let mut Copy = BBTreeMap::new();

		for (Signature, ID) in Source.range_cloned::<String, _>(..) {
			let _ = Copy.insert(Signature, ID);
		}

		Copy
	}

	/// Publishes a new immutable snapshot of the actor-owned read state.
	fn Publish(&self) {
		self.Snapshot.publish(Arc::new(TasksSnapshot {
			ActiveExecutions:Arc::clone(&self.ActiveExecutions),

			TaskDefinitions:Arc::clone(&self.TaskDefinitions),

			TaskProviders:Arc::clone(&self.TaskProviders),

			TaskSignatures:Arc::clone(&self.TaskSignatures),
		}));
	}

	/// Evicts the oldest non-active task definitions beyond
	/// `MaxRetainedDefinitions` from `NextDefinitions`.
	fn PruneDefinitions(&self, NextDefinitions:&mut BBTreeMap<u64, Value>) {
		let IDs:Vec<u64> = NextDefinitions
			.range_cloned::<u64, _>(..)
			.map(|(ID, _)| ID)
			.collect();

		if IDs.len() <= MaxRetainedDefinitions {
			return;
		}

		let mut Excess = IDs.len() - MaxRetainedDefinitions;

		for ID in IDs {
			if Excess == 0 {
				break;
			}

			let Active = self
				.ActiveExecutions
				.read(&ID, |_, Entry| {
					Entry.get("state").and_then(Value::as_str) != Some("ended")
				})
				.unwrap_or(false);

			if !Active {
				let _ = NextDefinitions.remove(&ID);

				Excess -= 1;
			}
		}
	}
}

impl Reactor for TasksReactor {

	type Command = Command;

	type Event = ();

	fn handle(&mut self, command:Self::Command, _out:&mut Outbox<Self::Event>) {
		match command {
			Command::NextID { reply } => {
				let Current = self.NextExecutionID;

				// `wrapping_add` matches the default atomic counter's wrap.
				self.NextExecutionID = Current.wrapping_add(1);

				let _ = reply.send(Current);
			},

			Command::Insert { id, definition, reply } => {
				let mut Next =
					Self::CopyActiveExecutions(&self.ActiveExecutions);

				let _ = Next.insert(id, definition);

				self.ActiveExecutions = Arc::new(Next);

				self.Publish();

				let _ = reply.send(());
			},

			Command::Remove { id, reply } => {
				let mut Next =
					Self::CopyActiveExecutions(&self.ActiveExecutions);

				let _ = Next.remove(&id);

				self.ActiveExecutions = Arc::new(Next);

				self.Publish();

				let _ = reply.send(());
			},

			Command::Finish { id, exit_code, reply } => {
				let EndedAt = std::time::SystemTime::now()
					.duration_since(std::time::UNIX_EPOCH)
					.map(|Duration| Duration.as_millis() as u64)
					.unwrap_or(0);

				let mut NextActive =
					Self::CopyActiveExecutions(&self.ActiveExecutions);

				let Changed = NextActive
					.update(&id, |_, Entry| {
						if !Entry.is_object() {
							*Entry = serde_json::json!({});
						}

						if let Some(Object) = Entry.as_object_mut() {
							Object.insert(
								"state".to_string(),

								serde_json::json!("ended"),
							);

							Object.insert(
								"endedAt".to_string(),

								serde_json::json!(EndedAt),
							);

							if let Some(Code) = exit_code {
								Object.insert(
									"exitCode".to_string(),

									serde_json::json!(Code),
								);
							}
						}
					})
					.is_some();

				if !Changed {
					let _ = NextActive.insert(
						id,

						serde_json::json!({
							"endedAt": EndedAt,
							"exitCode": exit_code,
							"id": id,
							"state": "ended",
						}),
					);
				}

				let Ended:Vec<u64> = NextActive
					.range_cloned::<u64, _>(..)
					.filter(|(_, Entry)| {
						Entry.get("state").and_then(Value::as_str)

							== Some("ended")
					})
					.map(|(ID, _)| ID)
					.collect();

				if Ended.len() > MaxRetainedExecutions {
					let Excess = Ended.len() - MaxRetainedExecutions;

					let mut NextDefinitions =
						Self::CopyTaskDefinitions(&self.TaskDefinitions);

					for ID in Ended.into_iter().take(Excess) {
						let _ = NextActive.remove(&ID);

						let _ = NextDefinitions.remove(&ID);
					}

					self.TaskDefinitions = Arc::new(NextDefinitions);
				}

				self.ActiveExecutions = Arc::new(NextActive);

				self.Publish();

				let _ = reply.send(());
			},

			Command::SetState { id, state, reply } => {
				let mut Next =
					Self::CopyActiveExecutions(&self.ActiveExecutions);

				let _ = Next.update(&id, |_, Entry| {
					if let Some(Object) = Entry.as_object_mut() {
						Object.insert(
							"state".to_string(),

							serde_json::json!(state),
						);
					}
				});

				self.ActiveExecutions = Arc::new(Next);

				self.Publish();

				let _ = reply.send(());
			},

			Command::StoreTask { id, definition, reply } => {
				let mut NextDefinitions =
					Self::CopyTaskDefinitions(&self.TaskDefinitions);

				let _ = NextDefinitions.insert(id, definition);

				self.PruneDefinitions(&mut NextDefinitions);

				self.TaskDefinitions = Arc::new(NextDefinitions);

				self.Publish();

				let _ = reply.send(());
			},

			Command::RegisterProvider { handle, task_type, reply } => {
				let mut NextProviders =
					Self::CopyTaskProviders(&self.TaskProviders);

				let _ = NextProviders.insert(
					u64::from(handle),

					serde_json::json!({
						"handle": handle,
						"type": task_type,
					}),
				);

				self.TaskProviders = Arc::new(NextProviders);

				self.Publish();

				let _ = reply.send(());
			},

			Command::UnregisterProvider { handle, reply } => {
				let mut NextProviders =
					Self::CopyTaskProviders(&self.TaskProviders);

				let _ = NextProviders.remove(&u64::from(handle));

				self.TaskProviders = Arc::new(NextProviders);

				self.Publish();

				let _ = reply.send(());
			},

			Command::RememberTaskSignature { signature, id, reply } => {
				let mut NextSignatures =
					Self::CopyTaskSignatures(&self.TaskSignatures);

				let _ = NextSignatures.insert(signature, id);

				let Keys:Vec<String> = NextSignatures
					.range_cloned::<String, _>(..)
					.map(|(Signature, _)| Signature)
					.collect();

				if Keys.len() > MaxRetainedSignatures {
					let Excess = Keys.len() - MaxRetainedSignatures;

					for Signature in Keys.into_iter().take(Excess) {
						let _ = NextSignatures.remove(&Signature);
					}
				}

				self.TaskSignatures = Arc::new(NextSignatures);

				self.Publish();

				let _ = reply.send(());
			},

			Command::PruneEndedExecutions { reply } => {
				let Ended:Vec<u64> = self
					.ActiveExecutions
					.range_cloned::<u64, _>(..)
					.filter(|(_, Entry)| {
						Entry.get("state").and_then(Value::as_str)

							== Some("ended")
					})
					.map(|(ID, _)| ID)
					.collect();

				if Ended.len() > MaxRetainedExecutions {
					let Excess = Ended.len() - MaxRetainedExecutions;

					let mut NextActive =
						Self::CopyActiveExecutions(&self.ActiveExecutions);

					let mut NextDefinitions =
						Self::CopyTaskDefinitions(&self.TaskDefinitions);

					for ID in Ended.into_iter().take(Excess) {
						let _ = NextActive.remove(&ID);

						let _ = NextDefinitions.remove(&ID);
					}

					self.ActiveExecutions = Arc::new(NextActive);

					self.TaskDefinitions = Arc::new(NextDefinitions);

					self.Publish();
				}

				let _ = reply.send(());
			},

			Command::PruneTaskDefinitions { reply } => {
				let IDs:Vec<u64> = self
					.TaskDefinitions
					.range_cloned::<u64, _>(..)
					.map(|(ID, _)| ID)
					.collect();

				if IDs.len() > MaxRetainedDefinitions {
					let mut NextDefinitions =
						Self::CopyTaskDefinitions(&self.TaskDefinitions);

					self.PruneDefinitions(&mut NextDefinitions);

					self.TaskDefinitions = Arc::new(NextDefinitions);

					self.Publish();
				}

				let _ = reply.send(());
			},
		}
	}
}
