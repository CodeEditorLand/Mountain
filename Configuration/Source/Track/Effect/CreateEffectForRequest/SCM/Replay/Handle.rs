//! # CreateEffectForRequest::SCM::Replay::Handle: cloneable handle to the retained SCM replay actor
//!
//! ## Contract
//!
//! - `Handle::new()` / `Handle::With_Limits` construct the handle synchronously
//!   without spawning; the actor starts lazily on the first async command.
//! - Writers serialize through an async write gate, send a typed command to the
//!   bounded actor mailbox and await the reply, so an awaited write is
//!   immediately visible to the next command and to the published status.
//! - `Read` / `Snapshot_Status` / `Generation` read the latest immutable
//!   `Arc<Status>` and never take the write gate.
//! - `Snapshot` sends a read command through the actor mailbox (so it observes
//!   every previously awaited write) and returns the flattened replay payload.
//!
//! ## Limits
//!
//! - The actor task is detached: it ends when every handle clone is dropped and
//!   queued commands drain. `Shutdown` closes it to writes and clears its
//!   retained state.
//! - The handle must be used inside a Tokio runtime once the actor is started.

use std::sync::Arc;

use ::Reactor::{
	Actor::{ReactorHandle, spawn},
	Latest,
};
use serde_json::Value;
use tokio::sync::{Mutex as AsyncMutex, OnceCell, oneshot};

use super::{
	Actor::SCMReplayActor,
	Command::Command,
	Limits::Limits,
	Outcome::{ForgetOutcome, RecordOutcome, ShutdownOutcome},
	Snapshot::Snapshot as ReplaySnapshot,
	Status::Status,
};

/// Cheaply cloneable handle to the lazily started retained SCM replay actor.
#[derive(Clone)]
pub struct Handle {
	/// Latest immutable status snapshot.
	Status:Latest<Arc<Status>>,

	/// Handle to the lazily started actor, shared across clones.
	Actor:Arc<OnceCell<ReactorHandle<Command>>>,

	/// Async gate that orders write commands issued through this handle.
	WriteGate:Arc<AsyncMutex<()>>,

	/// Bounds applied when the actor starts.
	Limits:Limits,
}

impl Handle {
	/// Creates a handle with the default bounds.
	pub fn new() -> Self { Self::With_Limits(Limits::default()) }

	/// Creates a handle whose actor applies `Limits` when it starts.
	pub fn With_Limits(Limits:Limits) -> Self {
		Self {
			Status:Latest::new(Arc::new(Status::default())),

			Actor:Arc::new(OnceCell::new()),

			WriteGate:Arc::new(AsyncMutex::new(())),

			Limits,
		}
	}

	/// Runs `Access` with the latest immutable status snapshot.
	pub fn Read<R>(&self, Access:impl FnOnce(&Status) -> R) -> R {
		let Current = self.Status.borrow();

		Access(&**Current)
	}

	/// Returns a cheap `Arc` clone of the latest immutable status snapshot.
	pub fn Snapshot_Status(&self) -> Arc<Status> {
		Arc::clone(&*self.Status.borrow())
	}

	/// Returns the current generation owning `Handle`, or `0` when absent.
	pub fn Generation(&self, Handle:u32) -> u64 {
		self.Read(|Status| {
			Status
				.Providers
				.get(&Handle)
				.map(|Provider| Provider.Generation)
				.unwrap_or(0)
		})
	}

	/// Retains `Payload` for provider `Handle` against its current generation.
	pub async fn Record(
		&self,

		Handle:u32,

		Payload:Value,
	) -> Option<RecordOutcome> {
		self.Dispatch_Write(|Reply| {
			Command::Record { Handle, Payload, ExpectedGeneration:None, Reply }
		})
		.await
	}

	/// Retains `Payload` only when `ExpectedGeneration` still owns `Handle`.
	pub async fn Record_Expected(
		&self,

		Handle:u32,

		ExpectedGeneration:u64,

		Payload:Value,
	) -> Option<RecordOutcome> {
		self.Dispatch_Write(|Reply| {
			Command::Record {
				Handle,
				Payload,
				ExpectedGeneration:Some(ExpectedGeneration),
				Reply,
			}
		})
		.await
	}

	/// Clears the retained log for provider `Handle` unconditionally.
	pub async fn Forget(&self, Handle:u32) -> Option<ForgetOutcome> {
		self.Dispatch_Write(|Reply| {
			Command::Forget { Handle, ExpectedGeneration:None, Reply }
		})
		.await
	}

	/// Clears the retained log only when `ExpectedGeneration` still owns
	/// `Handle`; a newer registration is preserved and reported as stale.
	pub async fn Forget_Expected(
		&self,

		Handle:u32,

		ExpectedGeneration:u64,
	) -> Option<ForgetOutcome> {
		self.Dispatch_Write(|Reply| {
			Command::Forget {
				Handle,
				ExpectedGeneration:Some(ExpectedGeneration),
				Reply,
			}
		})
		.await
	}

	/// Captures every retained command in provider-handle then arrival order.
	pub async fn Snapshot(&self) -> Option<ReplaySnapshot> {
		let Actor = self.Actor().await;

		let (Reply, Taken) = oneshot::channel();

		if Actor.send(Command::Snapshot { Reply }).await.is_err() {
			dev_log!(
				"scm",
				"warn: [SCMReplayActor] replay actor is not accepting commands; \
				 snapshot skipped"
			);

			return None;
		}

		Taken.await.ok()
	}

	/// Clears all retained state and closes the actor to writes.
	pub async fn Shutdown(&self) -> Option<ShutdownOutcome> {
		self.Dispatch_Write(|Reply| Command::Shutdown { Reply }).await
	}

	/// Serializes one write through the ordering gate, sends the command built
	/// from `Build` to the actor and waits for its reply.
	async fn Dispatch_Write<R>(
		&self,

		Build:impl FnOnce(oneshot::Sender<R>) -> Command,
	) -> Option<R>
	where
		R: Send + 'static, {
		let _Gate = self.WriteGate.lock().await;

		let Actor = self.Actor().await;

		let (Reply, Applied) = oneshot::channel();

		if Actor.send(Build(Reply)).await.is_err() {
			dev_log!(
				"scm",
				"warn: [SCMReplayActor] replay actor is not accepting commands; \
				 write skipped"
			);

			return None;
		}

		Applied.await.ok()
	}

	/// Returns the actor handle, starting the actor on first use.
	async fn Actor(&self) -> &ReactorHandle<Command> {
		self.Actor
			.get_or_init(|| {
				async {
					let Limits = self.Limits;

					let (Actor, _Task) = spawn(
						SCMReplayActor::new(Limits, self.Status.clone()),
						Limits.CommandCapacity,
						|_Event:super::Event::Event| {},
					);

					Actor
				}
			})
			.await
	}
}

impl Default for Handle {
	fn default() -> Self { Self::new() }
}

use crate::dev_log;
