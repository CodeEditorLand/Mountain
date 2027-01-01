//! # LibraryMountain::Environment::Language::CommentsProvider: `Comments::ContractComments` over live host state
//!
//! ## Contract
//!
//! - Implements `Common::Comments::ContractComments` for `MountainEnvironment` on top of
//!   `ApplicationState.Feature.MainThread.Services` (`CommentControllers`,
//!   `CommentThreads`, `CommentingRanges`, `CommentThreadsViews`,
//!   `NextThreadID`).
//! - `CreateCommentController` mints a handle from `ServiceState.NextThreadID`
//!   and stores `{ handle, id, label, extensionId, registeredAt }` keyed by the
//!   handle string; `DisposeCommentController` removes the controller, its
//!   commenting ranges, its registered comment-thread views and every thread
//!   whose key or `controllerHandle` belongs to it.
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

#[async_trait]
impl Comments::ContractComments for MountainEnvironment {

	/// Creates a comment controller and returns its handle.
	async fn CreateCommentController(
		&self,

		ID:String,

		Label:String,
	) -> Result<u32, Error_Common::ErrorCommon> {
		if ID.is_empty() {
			return Err(Invalid::Fn(
				"ID",

				"A comment controller requires a non-empty id".to_string(),
			));
		}

		let State = &self.ApplicationState.Feature.MainThread.Services;

		let Handle = crate::MainThreadNext!(State.NextThreadID) as u32;

		if let Err(Refusal) =
			State.Registrations.Register_Comment(&Handle.to_string(), &ID)

		{
			return Err(Error_Common::ErrorCommon::ProviderRegistration {
				ProviderType:"CommentController".to_string(),

				Reason:Refusal.Message,
			});
		}

		crate::MainThreadWrite!(
			State.CommentControllers,

			Insert(
				Handle.to_string(),

				json!({
					"extensionId": Value::Null,

					"handle": Handle,

					"id": ID,

					"label": Label,

					"registeredAt": NowMillis::Fn(),
				}),
			)
		);

		EmitCommentsChanged::Fn(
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
	) -> Result<(), Error_Common::ErrorCommon> {
		let State = &self.ApplicationState.Feature.MainThread.Services;

		let HandleText = Handle.to_string();

		let _ = State.Registrations.Release_Comment(&HandleText);

		crate::MainThreadWrite!(State.CommentControllers, Remove(&HandleText));

		crate::MainThreadWrite!(State.CommentingRanges, Remove(&HandleText));

		for ViewKey in State.CommentThreadsViews.Keys() {
			if State
				.CommentThreadsViews
				.Get(&ViewKey)
				.and_then(|View| {
					View.get("controllerHandle")
						.and_then(Value::as_str)
						.map(|Text| Text == HandleText.as_str())
				})
				.unwrap_or(false)

			{
				crate::MainThreadWrite!(
					State.CommentThreadsViews,

					Remove(&ViewKey)
				);
			}
		}

		let Prefix = format!("{}:", Handle);

		for Key in State.CommentThreads.Keys() {
			if Key.starts_with(&Prefix)

				|| State
					.CommentThreads
					.Get(&Key)
					.and_then(|Thread| {
						Thread
							.get("controllerHandle")
							.and_then(Value::as_str)
							.map(|Text| Text == HandleText.as_str())
					})
					.unwrap_or(false)

			{
				crate::MainThreadWrite!(State.CommentThreads, Remove(&Key));
			}
		}

		EmitCommentsChanged::Fn(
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
	) -> Result<u32, Error_Common::ErrorCommon> {
		let State = &self.ApplicationState.Feature.MainThread.Services;

		let ControllerText = ControllerHandle.to_string();

		if !State.CommentControllers.Contains(&ControllerText) {
			return Err(Invalid::Fn(
				"ControllerHandle",

				format!("Unknown comment controller {}", ControllerHandle),
			));
		}

		let ThreadHandle = crate::MainThreadNext!(State.NextThreadID) as u32;

		let Key = format!("{}:{}", ControllerHandle, ThreadHandle);

		crate::MainThreadWrite!(
			State.CommentThreads,

			Insert(
				Key.clone(),

				json!({
					"applicability": Value::Null,

					"collapsibleState": Value::Null,

					"comments": Comments,

					"contextValue": Value::Null,

					"controllerHandle": ControllerText,

					"createdAt": NowMillis::Fn(),

					"label": Value::Null,

					"range": Range,

					"state": Value::Null,

					"threadHandle": ThreadHandle,

					"threadId": ThreadHandle,

					"uri": URI.to_string(),

					"visible": false,
				}),
			)
		);

		EmitCommentsChanged::Fn(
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
	) -> Result<(), Error_Common::ErrorCommon> {
		let State = &self.ApplicationState.Feature.MainThread.Services;

		let Some(Key) = ThreadKeyForHandle::Fn(State, ThreadHandle) else {
			return Err(Invalid::Fn(
				"ThreadHandle",

				format!("Unknown comment thread {}", ThreadHandle),
			));
		};

		let Parsed = <Comments::DTO::Thread::CommentThreadUpdate::ThreadCommentThreadUpdate as serde::Deserialize>::deserialize(Update)
		.map_err(|Error| {
			Error_Common::ErrorCommon::SerializationError {
				Description:format!("CommentThreadUpdate: {}", Error),
			}
		})?;

		let mut Patch:Vec<(&str, Value)> = Vec::new();

		if let Some(Range) = Parsed.Range {
			Patch.push(("range", Range));
		}

		if let Some(CommentList) = Parsed.Comments {
			Patch.push((
				"comments",

				serde_json::to_value(&CommentList).map_err(|Error| {
					Error_Common::ErrorCommon::SerializationError {
						Description:format!(
							"CommentThreadUpdate.comments: {}",

							Error
						),
					}
				})?,
			));
		}

		if let Some(Collapsible) = Parsed.CollapsibleState {
			Patch.push((
				"collapsibleState",

				serde_json::to_value(&Collapsible).map_err(|Error| {
					Error_Common::ErrorCommon::SerializationError {
						Description:format!(
							"CommentThreadUpdate.collapsibleState: {}",

							Error
						),
					}
				})?,
			));
		}

		if let Some(State_) = Parsed.State {
			Patch.push((
				"state",

				serde_json::to_value(&State_).map_err(|Error| {
					Error_Common::ErrorCommon::SerializationError {
						Description:format!(
							"CommentThreadUpdate.state: {}",

							Error
						),
					}
				})?,
			));
		}

		if let Some(Applicability) = Parsed.Applicability {
			Patch.push((
				"applicability",

				serde_json::to_value(&Applicability).map_err(|Error| {
					Error_Common::ErrorCommon::SerializationError {
						Description:format!(
							"CommentThreadUpdate.applicability: {}",

							Error
						),
					}
				})?,
			));
		}

		if let Some(ContextValue) = Parsed.ContextValue {
			Patch.push(("contextValue", json!(ContextValue)));
		}

		if let Some(Label) = Parsed.Label {
			Patch.push(("label", json!(Label)));
		}

		crate::MainThreadWrite!(
			State.CommentThreads,

			UpdateEntry(&Key, move |Thread| {
				for (Name, Value_) in Patch {
					Thread.insert(Name.to_string(), Value_);
				}

				Thread.insert("updatedAt".to_string(), json!(NowMillis::Fn()));
			})
		);

		EmitCommentsChanged::Fn(
			self,

			"updateThread",

			&ControllerOfKey::Fn(&Key),

			&ThreadHandle.to_string(),

			State.CommentThreads.Get(&Key),
		);

		Ok(())
	}

	/// Disposes the comment thread identified by `ThreadHandle`.
	async fn DisposeCommentThread(
		&self,

		ThreadHandle:u32,
	) -> Result<(), Error_Common::ErrorCommon> {
		let State = &self.ApplicationState.Feature.MainThread.Services;

		if let Some(Key) = ThreadKeyForHandle::Fn(State, ThreadHandle) {
			crate::MainThreadWrite!(State.CommentThreads, Remove(&Key));

			EmitCommentsChanged::Fn(
				self,

				"deleteThread",

				&ControllerOfKey::Fn(&Key),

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
	) -> Result<(), Error_Common::ErrorCommon> {
		if ViewID.is_empty() {
			return Err(Invalid::Fn(
				"ViewID",

				"A comment-thread view requires a non-empty id".to_string(),
			));
		}

		let State = &self.ApplicationState.Feature.MainThread.Services;

		let ControllerText = ControllerHandle.to_string();

		if !State.CommentControllers.Contains(&ControllerText) {
			return Err(Invalid::Fn(
				"ControllerHandle",

				format!("Unknown comment controller {}", ControllerHandle),
			));
		}

		crate::MainThreadWrite!(
			State.CommentThreadsViews,

			Insert(
				ViewID.clone(),

				json!({
					"controllerHandle": ControllerText,

					"handle": ViewID,

					"registeredAt": NowMillis::Fn(),

					"viewId": ViewID,
				}),
			)
		);

		EmitCommentsChanged::Fn(
			self,

			"createView",

			&ControllerText,

			&ViewID,

			None,
		);

		Ok(())
	}

	/// Returns every comment thread owned by `ControllerHandle`.
	async fn GetCommentThreads(
		&self,

		ControllerHandle:u32,
	) -> Result<
		Vec<Comments::DTO::Thread::CommentThread::ThreadCommentThread>,

		Error_Common::ErrorCommon,

	> {
		let State = &self.ApplicationState.Feature.MainThread.Services;

		let ControllerText = ControllerHandle.to_string();

		let Prefix = format!("{}:", ControllerHandle);

		let mut Out = Vec::new();

		for Key in State.CommentThreads.Keys() {
			let Some(Stored) = State.CommentThreads.Get(&Key) else {
				continue;
			};

			if !(Key.starts_with(&Prefix)
				|| Stored
					.get("controllerHandle")
					.and_then(Value::as_str)
					.map(|Text| Text == ControllerText.as_str())
					.unwrap_or(false))

			{
				continue;
			}

			Out.push(ThreadFromStored::Fn(&Key, &Stored)?);
		}

		Ok(Out)
	}

	/// Sets the collapsible state of the comment thread `ThreadHandle`.
	async fn SetCommentThreadCollapsibleState(
		&self,

		ThreadHandle:u32,

		State_:Comments::DTO::Thread::CommentThreadCollapsibleState::ThreadCommentThreadCollapsibleState,
	) -> Result<(), Error_Common::ErrorCommon> {
		let State = &self.ApplicationState.Feature.MainThread.Services;

		let Some(Key) = ThreadKeyForHandle::Fn(State, ThreadHandle) else {
			return Err(Invalid::Fn(
				"ThreadHandle",

				format!("Unknown comment thread {}", ThreadHandle),
			));
		};

		let Serialized = serde_json::to_value(&State_).map_err(|Error| {
			Error_Common::ErrorCommon::SerializationError {
				Description:format!("CommentThreadCollapsibleState: {}", Error),
			}
		})?;

		crate::MainThreadWrite!(
			State.CommentThreads,

			UpdateEntry(&Key, move |Thread| {
				Thread
					.insert("collapsibleState".to_string(), Serialized.clone());

				Thread.insert("updatedAt".to_string(), json!(NowMillis::Fn()));
			})
		);

		EmitCommentsChanged::Fn(
			self,

			"updateThread",

			&ControllerOfKey::Fn(&Key),

			&ThreadHandle.to_string(),

			State.CommentThreads.Get(&Key),
		);

		Ok(())
	}

	/// Subscribes to comment-thread changes.
	async fn OnDidChangeCommentThreads(
		&self,

		ListenerHandle:u32,
	) -> Result<(), Error_Common::ErrorCommon> {
		SubscriptionProvider::Subscribe::Fn(
			"comments.onDidChangeCommentThreads",

			ListenerHandle,
		);

		Ok(())
	}

	/// Subscribes to active comment-thread changes.
	async fn OnDidChangeActiveCommentThread(
		&self,

		ListenerHandle:u32,
	) -> Result<(), Error_Common::ErrorCommon> {
		SubscriptionProvider::Subscribe::Fn(
			"comments.onDidChangeActiveCommentThread",

			ListenerHandle,
		);

		Ok(())
	}
}

pub mod Support;

pub mod Emit;

use std::sync::Arc;

use Common::{Comments, Error::Common as Error_Common};

use async_trait::async_trait;

use serde_json::{Value, json};

use tauri::{Emitter, Manager};

use super::super::MountainEnvironment::{MountainEnvironment, SubscriptionProvider};

use crate::{
	ApplicationState::State::FeatureState::Runtime::MainThreadFeatures::Features::ServiceState::FeaturesServiceState as ServiceState,
	RunTime::ApplicationRunTime::RunTimeApplicationRunTime as ApplicationRunTime,
};

pub use Support::*;

pub use Emit::*;
