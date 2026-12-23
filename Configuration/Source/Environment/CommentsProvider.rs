//! # LibraryMountain::Environment::CommentsProvider: `Comments::Trait` over live host state
//!
//! ## Contract
//!
//! - Implements `Common::Comments::Trait` for `MountainEnvironment` on top of
//!   `ApplicationState.Feature.MainThread.Services` (`CommentControllers`,
//!   `CommentThreads`, `CommentingRanges`, `CommentThreadsViews`,
//!   `NextThreadID`).
//! - `CreateCommentController` mints a handle from `ServiceState.NextThreadID`
//!   and stores `{ handle, id, label, extensionId, registeredAt }` keyed by the
//!   handle string; `DisposeCommentController` removes the controller, its
//!   commenting ranges and every thread whose key or `controllerHandle` belongs
//!   to it.
//! - `CreateCommentThread` requires a registered controller, mints a thread
//!   handle from the same counter and stores the thread under
//!   `controllerHandle:threadHandle` with `{ controllerHandle, threadHandle,
//!   threadId, uri, range, comments, collapsibleState, state, applicability,
//!   contextValue, label, visible, createdAt }`.
//! - `UpdateCommentThread` parses `DTO::CommentThreadUpdate` and merges only
//!   the fields it carries (`range`, `comments`, `collapsibleState`, `state`,
//!   `applicability`, `contextValue`, `label`); a malformed update is
//!   `SerializationError` and an unknown thread is `InvalidArgument`.
//! - `GetCommentThreads` returns every thread owned by the controller, rebuilt
//!   from the stored snapshot into `DTO::CommentThread` (stored enum fields are
//!   serialised enum values, opaque `range` is passed through).
//! - `SetCommentThreadCollapsibleState` writes the serialised
//!   `DTO::CommentThreadCollapsibleState` into the thread's `collapsibleState`.
//! - `DisposeCommentThread` removes the thread; disposing an unknown handle is
//!   an idempotent no-op.
//! - `RegisterCommentThreadView` requires a registered controller and stores `{
//!   viewId, handle, controllerHandle, registeredAt }` keyed by `ViewID`.
//! - `OnDidChangeCommentThreads` and `OnDidChangeActiveCommentThread` record
//!   their `ListenerHandle` through `SubscriptionProvider` under
//!   `comments.onDidChangeCommentThreads` and
//!   `comments.onDidChangeActiveCommentThread`.
//! - Every mutation (`CreateCommentController`, `DisposeCommentController`,
//!   `CreateCommentThread`, `UpdateCommentThread`, `DisposeCommentThread`,
//!   `RegisterCommentThreadView`, `SetCommentThreadCollapsibleState`) emits
//!   `sky://comments/threads-changed` with `{ action, controllerHandle,
//!   threadHandle, thread? }` through `EmitCommentsChanged`, matching the
//!   MainThread services stream so Sky mirrors trait-driven comment state too.
//! - `CommentsSnapshot` builds the full seed snapshot `{ controllers: [{
//!   handle, id?, label?, extensionId?, features?, ranges?, ... }], threads: [{
//!   controllerHandle, threadHandle, thread }], activeThread: {
//!   controllerHandle, threadHandle } | null }` from the live `ServiceState`
//!   registries (`CommentControllers`, `CommentThreads`, `CommentingRanges`).
//!   The `sky:comments:snapshot` IPC command returns it and Sky's
//!   `InstallComments` fetches it on install and on `cel:services-ready`, so
//!   the mirror starts populated (state machine: `CommentLoaded` (mirror
//!   observed an event or seed) -> `Synced` (Mountain snapshot applied)). The
//!   active thread is the first stored thread whose `visible` flag is `true`
//!   (set by `revealCommentThread`).
//! - Reverse callback senders: `SendProvideCommentingRanges`,
//!   `SendCreateCommentThreadTemplate`, `SendUpdateCommentThreadTemplate`,
//!   `SendUpdateCommentThread`, `SendDeleteCommentThread`,
//!   `SendSetActiveComment` and `SendToggleReaction` send the compiled
//!   `extHostComments.js` callbacks (`ExtHostComments$provideCommentingRanges`,
//!   `$createCommentThreadTemplate`, `$updateCommentThreadTemplate`,
//!   `$updateCommentThread`, `$deleteCommentThread`, `$setActiveComment`,
//!   `$toggleReaction`) to `cocoon-main`; they return the transport error text
//!   when the run time or sidecar is unavailable.
//! - Refuses an empty controller id or view id, an unknown controller, thread
//!   or thread handle with `InvalidArgument` (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Sky's `Bridge/InstallComments.ts` receives the emitted state, mirrors it
//!   and paints the workbench Comments viewlet through the exposed
//!   `ICommentService` (`__CEL_SERVICES__.Comment`/`CommentService`);
//!   `revealThread` is forwarded as the active/current thread. Pre-install
//!   state is replayed through `CommentsSnapshot` (`sky:comments:snapshot`),
//!   which Sky fetches on install and on `cel:services-ready`; the local
//!   `__CEL_COMMENTS_SEED__`/`cel:comments:seed` seed remains supported for
//!   tests and bootstrap-time pre-fetched state. When the snapshot command is
//!   unavailable (IPC failure or a host without the arm) the mirror holds only
//!   changes observed after its listener registers.
//! - `UpdateCommentThread` accepts only the `DTO::CommentThreadUpdate` shape;
//!   the MainThread handler's `changes` array is not interpreted here.
//! - Controller and thread handles share the `NextThreadID` counter with
//!   Mountain-minted thread ids; ext-host handles are kept as supplied.
//! - `OnDidChangeCommentThreads` and `OnDidChangeActiveCommentThread` record
//!   listener handles in the reserved `SubscriptionProvider` registry, which is
//!   bookkeeping only and delivers nothing.
//! - The senders are invoked from `MainThreadServices` for the template and
//!   thread mutations it owns: `createCommentThread` (template) calls
//!   `SendCreateCommentThreadTemplate`, `updateCommentThread` (template range
//!   change) calls `SendUpdateCommentThreadTemplate` and (any non-empty
//!   `changes` object) calls `SendUpdateCommentThread`, `deleteCommentThread`
//!   calls `SendDeleteCommentThread`, and `revealCommentThread` calls
//!   `SendSetActiveComment`. `SendProvideCommentingRanges` and
//!   `SendToggleReaction` remain called by Sky's comment bridge / workbench
//!   commands (`cocoon:request`), because no `MainThreadServices` arm maps to
//!   them. The `$revealCommentThread`/`$hideCommentThread` names are
//!   `MainThreadComments` methods (handled by `MainThreadServices`), and
//!   `$acceptCommentThreads` has no compiled ext-host method.

use std::sync::Arc;

use Common::{Comments, Error::Common as Error_Common};
use async_trait::async_trait;
use serde_json::{Value, json};
use tauri::{Emitter, Manager};

use super::MountainEnvironment::{MountainEnvironment, SubscriptionProvider};
use crate::{
	ApplicationState::State::FeatureState::MainThreadFeatures::ServiceState,
	RunTime::ApplicationRunTime::ApplicationRunTime,
};

/// Current wall-clock time in milliseconds since the Unix epoch.
fn NowMillis() -> u64 {
	std::time::SystemTime::now()
		.duration_since(std::time::UNIX_EPOCH)
		.map(|Duration| Duration.as_millis() as u64)
		.unwrap_or(0)
}

/// Builds an `InvalidArgument` error.
fn Invalid(ArgumentName:&str, Reason:String) -> Error_Common::Enum {
	Error_Common::Enum::InvalidArgument {
		ArgumentName:ArgumentName.to_string(),

		Reason,
	}
}

/// Reads a URI-shaped JSON value into its string form.
fn URIText(Value_:&Value) -> String {
	match Value_ {
		Value::String(Text) => Text.clone(),

		Value::Object(Object) => {
			Object
				.get("external")
				.or_else(|| Object.get("value"))
				.or_else(|| Object.get("path"))
				.and_then(Value::as_str)
				.unwrap_or("")
				.to_string()
		},

		_ => String::new(),
	}
}

/// Emits one `sky://comments/threads-changed` snapshot so Sky can mirror
/// comment state instead of leaving it Mountain-only. Shared with
/// `MainThreadServices` so the trait and MainThread streams stay identical.
pub fn EmitCommentsChanged(
	Environment:&MountainEnvironment,

	Action:&str,

	ControllerHandle:&str,

	ThreadHandle:&str,

	Thread:Option<Value>,
) {
	let mut Payload = json!({
		"action": Action,
		"controllerHandle": ControllerHandle,
		"threadHandle": ThreadHandle,
	});

	if let Some(Thread) = Thread {
		if let Some(Object) = Payload.as_object_mut() {
			Object.insert("thread".to_string(), Thread);
		}
	}

	let _ = Environment
		.ApplicationHandle
		.emit("sky://comments/threads-changed", Payload);
}

/// Builds the full comment-state seed snapshot Sky mirrors on install.
///
/// The reply shape matches Sky's `__CEL_COMMENTS_SEED__`/`cel:comments:seed`
/// seed: `{ controllers, threads, activeThread }`. Every controller carries
/// its stored metadata plus the commenting ranges keyed by its handle; every
/// thread is `{ controllerHandle, threadHandle, thread }` where `thread` is the
/// stored snapshot (the same value `EmitCommentsChanged` sends per mutation).
/// `activeThread` is the first stored thread flagged `visible: true`, or
/// `null` when none is revealed.
pub fn CommentsSnapshot(Environment:&MountainEnvironment) -> Value {
	let State = &Environment.ApplicationState.Feature.MainThread.Services;

	let mut Controllers:Vec<Value> = Vec::new();

	for Key in State.CommentControllers.Keys() {
		let Some(Stored) = State.CommentControllers.Get(&Key) else {
			continue;
		};

		let mut Entry = if Stored.is_object() {
			Stored.clone()
		} else {
			json!({ "value": Stored })
		};

		if let Some(Object) = Entry.as_object_mut() {
			Object.insert("handle".to_string(), json!(Key.clone()));

			if let Some(Ranges) = State.CommentingRanges.Get(&Key) {
				Object.insert("ranges".to_string(), Ranges);
			}
		}

		Controllers.push(Entry);
	}

	let mut Threads:Vec<Value> = Vec::new();

	let mut ActiveThread:Option<Value> = None;

	for Key in State.CommentThreads.Keys() {
		let Some(Stored) = State.CommentThreads.Get(&Key) else {
			continue;
		};

		let ControllerHandle = Stored
			.get("controllerHandle")
			.and_then(Value::as_str)
			.map(str::to_string)
			.unwrap_or_else(|| ControllerOfKey(&Key));

		let ThreadHandle = match Stored.get("threadHandle") {
			Some(Value::String(Text)) => Text.clone(),

			Some(Value::Number(Number)) => Number.to_string(),

			_ => {
				Key.split_once(':')
					.map(|(_, Handle)| Handle.to_string())
					.unwrap_or_else(|| Key.clone())
			},
		};

		if ActiveThread.is_none()
			&& Stored.get("visible").and_then(Value::as_bool) == Some(true)
		{
			ActiveThread = Some(json!({
				"controllerHandle": ControllerHandle.clone(),
				"threadHandle": ThreadHandle.clone(),
			}));
		}

		Threads.push(json!({
			"controllerHandle": ControllerHandle,
			"thread": Stored,
			"threadHandle": ThreadHandle,
		}));
	}

	json!({
		"activeThread": ActiveThread.unwrap_or(Value::Null),
		"controllers": Controllers,
		"threads": Threads,
	})
}

/// Reads the controller handle out of a `controllerHandle:threadHandle`
/// registry key.
fn ControllerOfKey(Key:&str) -> String {
	Key.split(':').next().unwrap_or("").to_string()
}

/// Finds the registry key of the thread identified by `ThreadHandle`.
fn ThreadKeyForHandle(State:&ServiceState, ThreadHandle:u32) -> Option<String> {
	let Handle = ThreadHandle.to_string();

	for Key in State.CommentThreads.Keys() {
		if Key == Handle || Key.ends_with(&format!(":{}", Handle)) {
			return Some(Key);
		}

		if let Some(Stored) = State.CommentThreads.Get(&Key) {
			let StoredHandle = Stored.get("threadHandle").and_then(|Value_| {
				match Value_ {
					Value::String(Text) => Some(Text.clone()),

					Value::Number(Number) => Some(Number.to_string()),

					_ => None,
				}
			});

			if StoredHandle.as_deref() == Some(Handle.as_str()) {
				return Some(Key);
			}
		}
	}

	None
}

/// Returns the managed `ApplicationRunTime`, or `None` when it is absent.
fn RuntimeOf(
	Environment:&MountainEnvironment,
) -> Option<Arc<ApplicationRunTime>> {
	Environment
		.ApplicationHandle
		.try_state::<Arc<ApplicationRunTime>>()
		.map(|State| State.inner().clone())
}

/// Sends `ExtHostComments$provideCommentingRanges` and returns the ranges
/// reply.
///
/// # Errors
///
/// Returns the transport error text when the extension host is unavailable.
pub async fn SendProvideCommentingRanges(
	Environment:&MountainEnvironment,

	ControllerHandle:u32,

	Uri:Value,
) -> Result<Value, String> {
	let Some(_RunTime) = RuntimeOf(Environment) else {
		return Err(
			"ApplicationRunTime is not managed; cannot reach ExtHostComments"
				.to_string(),
		);
	};

	crate::Vine::Client::SendRequest::Fn(
		"cocoon-main",
		"ExtHostComments$provideCommentingRanges".to_string(),
		json!([ControllerHandle, Uri]),
		5000,
	)
	.await
	.map_err(|Error| format!("{:?}", Error))
}

/// Sends `ExtHostComments$createCommentThreadTemplate`.
///
/// # Errors
///
/// Returns the transport error text when the extension host is unavailable.
pub async fn SendCreateCommentThreadTemplate(
	Environment:&MountainEnvironment,

	ControllerHandle:u32,

	Uri:Value,

	Range:Value,

	EditorId:Value,
) -> Result<(), String> {
	let Some(_RunTime) = RuntimeOf(Environment) else {
		return Err(
			"ApplicationRunTime is not managed; cannot reach ExtHostComments"
				.to_string(),
		);
	};

	crate::Vine::Client::SendRequest::Fn(
		"cocoon-main",
		"ExtHostComments$createCommentThreadTemplate".to_string(),
		json!([ControllerHandle, Uri, Range, EditorId]),
		5000,
	)
	.await
	.map(|_| ())
	.map_err(|Error| format!("{:?}", Error))
}

/// Sends `ExtHostComments$updateCommentThreadTemplate`.
///
/// # Errors
///
/// Returns the transport error text when the extension host is unavailable.
pub async fn SendUpdateCommentThreadTemplate(
	Environment:&MountainEnvironment,

	ControllerHandle:u32,

	ThreadHandle:u32,

	Range:Value,
) -> Result<(), String> {
	let Some(_RunTime) = RuntimeOf(Environment) else {
		return Err(
			"ApplicationRunTime is not managed; cannot reach ExtHostComments"
				.to_string(),
		);
	};

	crate::Vine::Client::SendRequest::Fn(
		"cocoon-main",
		"ExtHostComments$updateCommentThreadTemplate".to_string(),
		json!([ControllerHandle, ThreadHandle, Range]),
		5000,
	)
	.await
	.map(|_| ())
	.map_err(|Error| format!("{:?}", Error))
}

/// Sends `ExtHostComments$updateCommentThread` with the workbench
/// `CommentThreadChanges` object.
///
/// # Errors
///
/// Returns the transport error text when the extension host is unavailable.
pub async fn SendUpdateCommentThread(
	Environment:&MountainEnvironment,

	ControllerHandle:u32,

	ThreadHandle:u32,

	Changes:Value,
) -> Result<(), String> {
	let Some(_RunTime) = RuntimeOf(Environment) else {
		return Err(
			"ApplicationRunTime is not managed; cannot reach ExtHostComments"
				.to_string(),
		);
	};

	crate::Vine::Client::SendRequest::Fn(
		"cocoon-main",
		"ExtHostComments$updateCommentThread".to_string(),
		json!([ControllerHandle, ThreadHandle, Changes]),
		5000,
	)
	.await
	.map(|_| ())
	.map_err(|Error| format!("{:?}", Error))
}

/// Sends `ExtHostComments$deleteCommentThread`.
///
/// # Errors
///
/// Returns the transport error text when the extension host is unavailable.
pub async fn SendDeleteCommentThread(
	Environment:&MountainEnvironment,

	ControllerHandle:u32,

	ThreadHandle:u32,
) -> Result<(), String> {
	let Some(_RunTime) = RuntimeOf(Environment) else {
		return Err(
			"ApplicationRunTime is not managed; cannot reach ExtHostComments"
				.to_string(),
		);
	};

	crate::Vine::Client::SendNotification::Fn(
		"cocoon-main".to_string(),
		"ExtHostComments$deleteCommentThread".to_string(),
		json!([ControllerHandle, ThreadHandle]),
	)
	.await
	.map_err(|Error| format!("{:?}", Error))
}

/// Sends `ExtHostComments$setActiveComment`.
///
/// # Errors
///
/// Returns the transport error text when the extension host is unavailable.
pub async fn SendSetActiveComment(
	Environment:&MountainEnvironment,

	ControllerHandle:u32,

	CommentInfo:Value,
) -> Result<(), String> {
	let Some(_RunTime) = RuntimeOf(Environment) else {
		return Err(
			"ApplicationRunTime is not managed; cannot reach ExtHostComments"
				.to_string(),
		);
	};

	crate::Vine::Client::SendRequest::Fn(
		"cocoon-main",
		"ExtHostComments$setActiveComment".to_string(),
		json!([ControllerHandle, CommentInfo]),
		5000,
	)
	.await
	.map(|_| ())
	.map_err(|Error| format!("{:?}", Error))
}

/// Sends `ExtHostComments$toggleReaction` and returns the handler reply.
///
/// # Errors
///
/// Returns the transport error text when the extension host is unavailable.
pub async fn SendToggleReaction(
	Environment:&MountainEnvironment,

	ControllerHandle:u32,

	ThreadHandle:u32,

	Uri:Value,

	Comment:Value,

	Reaction:Value,
) -> Result<Value, String> {
	let Some(_RunTime) = RuntimeOf(Environment) else {
		return Err(
			"ApplicationRunTime is not managed; cannot reach ExtHostComments"
				.to_string(),
		);
	};

	crate::Vine::Client::SendRequest::Fn(
		"cocoon-main",
		"ExtHostComments$toggleReaction".to_string(),
		json!([ControllerHandle, ThreadHandle, Uri, Comment, Reaction]),
		5000,
	)
	.await
	.map_err(|Error| format!("{:?}", Error))
}

/// Rebuilds a `CommentThread` DTO from a stored snapshot.
fn ThreadFromStored(
	Key:&str,

	Stored:&Value,
) -> Result<Comments::DTO::CommentThread, Error_Common::Enum> {
	let URI = Stored.get("uri").map(URIText).unwrap_or_default();

	let Range = Stored.get("range").cloned().unwrap_or(Value::Null);

	let CommentList = match Stored.get("comments") {
		Some(Value::Array(Items)) => {
			serde_json::from_value::<Vec<Comments::DTO::Comment>>(Value::Array(
				Items.clone(),
			))
			.map_err(|Error| {
				Error_Common::Enum::SerializationError {
					Description:format!(
						"CommentThreads['{}'].comments: {}",
						Key, Error
					),
				}
			})?
		},

		_ => Vec::new(),
	};

	let CollapsibleState = match Stored.get("collapsibleState") {
		Some(Value_) if !Value_.is_null() => {
			Some(
				serde_json::from_value::<
					Comments::DTO::CommentThreadCollapsibleState,
				>(Value_.clone())
				.map_err(|Error| {
					Error_Common::Enum::SerializationError {
						Description:format!(
							"CommentThreads['{}'].collapsibleState: {}",
							Key, Error
						),
					}
				})?,
			)
		},

		_ => None,
	};

	let State =
		match Stored.get("state") {
			Some(Value_) if !Value_.is_null() => Some(
				serde_json::from_value::<Comments::DTO::CommentThreadState>(
					Value_.clone(),
				)
				.map_err(|Error| {
					Error_Common::Enum::SerializationError {
						Description:format!(
							"CommentThreads['{}'].state: {}",
							Key, Error
						),
					}
				})?,
			),

			_ => None,
		};

	let Applicability = match Stored.get("applicability") {
		Some(Value_) if !Value_.is_null() => {
			Some(
				serde_json::from_value::<
					Comments::DTO::CommentThreadApplicability,
				>(Value_.clone())
				.map_err(|Error| {
					Error_Common::Enum::SerializationError {
						Description:format!(
							"CommentThreads['{}'].applicability: {}",
							Key, Error
						),
					}
				})?,
			)
		},

		_ => None,
	};

	let ContextValue =
		Stored.get("contextValue").and_then(Value::as_str).map(str::to_string);

	let Label = Stored.get("label").and_then(Value::as_str).map(str::to_string);

	Ok(Comments::DTO::CommentThread {
		URI,
		Range,
		Comments:CommentList,
		CollapsibleState,
		State,
		Applicability,
		ContextValue,
		Label,
	})
}

#[async_trait]
impl Comments::Trait for MountainEnvironment {
	/// Creates a comment controller and returns its handle.
	async fn CreateCommentController(
		&self,

		ID:String,

		Label:String,
	) -> Result<u32, Error_Common::Enum> {
		if ID.is_empty() {
			return Err(Invalid(
				"ID",
				"A comment controller requires a non-empty id".to_string(),
			));
		}

		let State = &self.ApplicationState.Feature.MainThread.Services;

		let Handle = State.NextThreadID.Next() as u32;

		State.CommentControllers.Insert(
			Handle.to_string(),
			json!({
				"extensionId": Value::Null,

				"handle": Handle,

				"id": ID,

				"label": Label,

				"registeredAt": NowMillis(),
			}),
		);

		EmitCommentsChanged(
			self,
			"registerController",
			&Handle.to_string(),
			"",
			Some(json!({
				"extensionId": Value::Null,
				"id": ID,
				"label": Label,
			})),
		);

		Ok(Handle)
	}

	/// Disposes the controller, its ranges and its threads.
	async fn DisposeCommentController(
		&self,

		Handle:u32,
	) -> Result<(), Error_Common::Enum> {
		let State = &self.ApplicationState.Feature.MainThread.Services;

		let HandleText = Handle.to_string();

		State.CommentControllers.Remove(&HandleText);

		State.CommentingRanges.Remove(&HandleText);

		let Prefix = format!("{}:", Handle);

		for Key in State.CommentThreads.Keys() {
			let Belongs = Key.starts_with(&Prefix)
				|| State
					.CommentThreads
					.Get(&Key)
					.and_then(|Thread| {
						Thread
							.get("controllerHandle")
							.and_then(Value::as_str)
							.map(|Text| Text == HandleText.as_str())
					})
					.unwrap_or(false);

			if Belongs {
				State.CommentThreads.Remove(&Key);
			}
		}

		EmitCommentsChanged(
			self,
			"unregisterController",
			&HandleText,
			"",
			None,
		);

		Ok(())
	}

	/// Creates a comment thread on `URI` for a registered controller.
	async fn CreateCommentThread(
		&self,

		ControllerHandle:u32,

		URI:url::Url,

		Range:Value,

		Comments:Vec<Value>,
	) -> Result<u32, Error_Common::Enum> {
		let State = &self.ApplicationState.Feature.MainThread.Services;

		let ControllerText = ControllerHandle.to_string();

		if !State.CommentControllers.Contains(&ControllerText) {
			return Err(Invalid(
				"ControllerHandle",
				format!("Unknown comment controller {}", ControllerHandle),
			));
		}

		let ThreadHandle = State.NextThreadID.Next() as u32;

		let Key = format!("{}:{}", ControllerHandle, ThreadHandle);

		State.CommentThreads.Insert(
			Key.clone(),
			json!({
				"applicability": Value::Null,

				"collapsibleState": Value::Null,

				"comments": Comments,

				"contextValue": Value::Null,

				"controllerHandle": ControllerText,

				"createdAt": NowMillis(),

				"label": Value::Null,

				"range": Range,

				"state": Value::Null,

				"threadHandle": ThreadHandle,

				"threadId": ThreadHandle,

				"uri": URI.to_string(),

				"visible": false,
			}),
		);

		EmitCommentsChanged(
			self,
			"createThread",
			&ControllerText,
			&ThreadHandle.to_string(),
			State.CommentThreads.Get(&Key),
		);

		Ok(ThreadHandle)
	}

	/// Applies a `DTO::CommentThreadUpdate` to a comment thread.
	async fn UpdateCommentThread(
		&self,

		ThreadHandle:u32,

		Update:Value,
	) -> Result<(), Error_Common::Enum> {
		let State = &self.ApplicationState.Feature.MainThread.Services;

		let Some(Key) = ThreadKeyForHandle(State, ThreadHandle) else {
			return Err(Invalid(
				"ThreadHandle",
				format!("Unknown comment thread {}", ThreadHandle),
			));
		};

		let Parsed =
			serde_json::from_value::<Comments::DTO::CommentThreadUpdate>(
				Update,
			)
			.map_err(|Error| {
				Error_Common::Enum::SerializationError {
					Description:format!("CommentThreadUpdate: {}", Error),
				}
			})?;

		let mut Patch:Vec<(&str, Value)> = Vec::new();

		if let Some(Range) = Parsed.Range {
			Patch.push(("range", Range));
		}

		if let Some(CommentList) = Parsed.Comments {
			let Serialized =
				serde_json::to_value(&CommentList).map_err(|Error| {
					Error_Common::Enum::SerializationError {
						Description:format!(
							"CommentThreadUpdate.comments: {}",
							Error
						),
					}
				})?;

			Patch.push(("comments", Serialized));
		}

		if let Some(Collapsible) = Parsed.CollapsibleState {
			let Serialized =
				serde_json::to_value(&Collapsible).map_err(|Error| {
					Error_Common::Enum::SerializationError {
						Description:format!(
							"CommentThreadUpdate.collapsibleState: {}",
							Error
						),
					}
				})?;

			Patch.push(("collapsibleState", Serialized));
		}

		if let Some(State_) = Parsed.State {
			let Serialized =
				serde_json::to_value(&State_).map_err(|Error| {
					Error_Common::Enum::SerializationError {
						Description:format!(
							"CommentThreadUpdate.state: {}",
							Error
						),
					}
				})?;

			Patch.push(("state", Serialized));
		}

		if let Some(Applicability) = Parsed.Applicability {
			let Serialized =
				serde_json::to_value(&Applicability).map_err(|Error| {
					Error_Common::Enum::SerializationError {
						Description:format!(
							"CommentThreadUpdate.applicability: {}",
							Error
						),
					}
				})?;

			Patch.push(("applicability", Serialized));
		}

		if let Some(ContextValue) = Parsed.ContextValue {
			Patch.push(("contextValue", json!(ContextValue)));
		}

		if let Some(Label) = Parsed.Label {
			Patch.push(("label", json!(Label)));
		}

		State.CommentThreads.UpdateEntry(&Key, |Thread| {
			for (Name, Value_) in Patch {
				Thread.insert(Name.to_string(), Value_);
			}

			Thread.insert("updatedAt".to_string(), json!(NowMillis()));
		});

		EmitCommentsChanged(
			self,
			"updateThread",
			&ControllerOfKey(&Key),
			&ThreadHandle.to_string(),
			State.CommentThreads.Get(&Key),
		);

		Ok(())
	}

	/// Disposes the comment thread identified by `ThreadHandle`.
	async fn DisposeCommentThread(
		&self,

		ThreadHandle:u32,
	) -> Result<(), Error_Common::Enum> {
		let State = &self.ApplicationState.Feature.MainThread.Services;

		if let Some(Key) = ThreadKeyForHandle(State, ThreadHandle) {
			let ControllerHandle = ControllerOfKey(&Key);

			State.CommentThreads.Remove(&Key);

			EmitCommentsChanged(
				self,
				"deleteThread",
				&ControllerHandle,
				&ThreadHandle.to_string(),
				None,
			);
		}

		Ok(())
	}

	/// Registers a comment-thread view for a registered controller.
	async fn RegisterCommentThreadView(
		&self,

		ViewID:String,

		ControllerHandle:u32,
	) -> Result<(), Error_Common::Enum> {
		if ViewID.is_empty() {
			return Err(Invalid(
				"ViewID",
				"A comment-thread view requires a non-empty id".to_string(),
			));
		}

		let State = &self.ApplicationState.Feature.MainThread.Services;

		let ControllerText = ControllerHandle.to_string();

		if !State.CommentControllers.Contains(&ControllerText) {
			return Err(Invalid(
				"ControllerHandle",
				format!("Unknown comment controller {}", ControllerHandle),
			));
		}

		State.CommentThreadsViews.Insert(
			ViewID.clone(),
			json!({
				"controllerHandle": ControllerText,

				"handle": ViewID,

				"registeredAt": NowMillis(),

				"viewId": ViewID,
			}),
		);

		EmitCommentsChanged(self, "createView", &ControllerText, &ViewID, None);

		Ok(())
	}

	/// Returns every comment thread owned by `ControllerHandle`.
	async fn GetCommentThreads(
		&self,

		ControllerHandle:u32,
	) -> Result<Vec<Comments::DTO::CommentThread>, Error_Common::Enum> {
		let State = &self.ApplicationState.Feature.MainThread.Services;

		let ControllerText = ControllerHandle.to_string();

		let Prefix = format!("{}:", ControllerHandle);

		let mut Out = Vec::new();

		for Key in State.CommentThreads.Keys() {
			let Some(Stored) = State.CommentThreads.Get(&Key) else {
				continue;
			};

			let Belongs = Key.starts_with(&Prefix)
				|| Stored
					.get("controllerHandle")
					.and_then(Value::as_str)
					.map(|Text| Text == ControllerText.as_str())
					.unwrap_or(false);

			if !Belongs {
				continue;
			}

			Out.push(ThreadFromStored(&Key, &Stored)?);
		}

		Ok(Out)
	}

	/// Sets the collapsible state of the comment thread `ThreadHandle`.
	async fn SetCommentThreadCollapsibleState(
		&self,

		ThreadHandle:u32,

		State_:Comments::DTO::CommentThreadCollapsibleState,
	) -> Result<(), Error_Common::Enum> {
		let State = &self.ApplicationState.Feature.MainThread.Services;

		let Some(Key) = ThreadKeyForHandle(State, ThreadHandle) else {
			return Err(Invalid(
				"ThreadHandle",
				format!("Unknown comment thread {}", ThreadHandle),
			));
		};

		let Serialized = serde_json::to_value(&State_).map_err(|Error| {
			Error_Common::Enum::SerializationError {
				Description:format!("CommentThreadCollapsibleState: {}", Error),
			}
		})?;

		State.CommentThreads.UpdateEntry(&Key, |Thread| {
			Thread.insert("collapsibleState".to_string(), Serialized.clone());

			Thread.insert("updatedAt".to_string(), json!(NowMillis()));
		});

		EmitCommentsChanged(
			self,
			"updateThread",
			&ControllerOfKey(&Key),
			&ThreadHandle.to_string(),
			State.CommentThreads.Get(&Key),
		);

		Ok(())
	}

	/// Subscribes to comment-thread changes.
	async fn OnDidChangeCommentThreads(
		&self,

		ListenerHandle:u32,
	) -> Result<(), Error_Common::Enum> {
		SubscriptionProvider::Subscribe(
			"comments.onDidChangeCommentThreads",
			ListenerHandle,
		);

		Ok(())
	}

	/// Subscribes to active comment-thread changes.
	async fn OnDidChangeActiveCommentThread(
		&self,

		ListenerHandle:u32,
	) -> Result<(), Error_Common::Enum> {
		SubscriptionProvider::Subscribe(
			"comments.onDidChangeActiveCommentThread",
			ListenerHandle,
		);

		Ok(())
	}
}
