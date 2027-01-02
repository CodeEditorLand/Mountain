//! # LibraryMountain::IPC::NotificationProgress::Handle: cloneable handle to the notification/progress actor
//!
//! ## Contract
//!
//! - `Handle::With_Emitter` constructs the handle synchronously without
//!   spawning; the actor starts lazily on the first async command.
//! - Writers serialize through an async write gate, send a typed command to the
//!   bounded actor mailbox and await the reply, so an awaited write is
//!   immediately visible to the next command and to the published status.
//! - The actor sink performs renderer emits through the injected `Emitter` and
//!   schedules one short-lived timer task per `Event::ArmFlush`; the timer
//!   sends `Command::FlushDue { ID, Generation, Now }` back to the actor, where
//!   a stale or superseded flush is ignored and counted.
//! - `Global(ApplicationHandle)` lazily binds the process-wide handle to the
//!   Tauri application handle, emitting through `IPC::SkyEmit::LogSkyEmit`.
//! - `Read` / `Snapshot_Status` read the latest immutable `Arc<Status>` and
//!   never take the write gate.
//!
//! ## Limits
//!
//! - The actor task is detached: it ends when every handle clone is dropped and
//!   queued commands drain. `Shutdown` clears active state and closes the actor
//!   to writes; armed timers fire within `Configuration::Window` and are then
//!   ignored as stale.
//! - The handle must be used inside a Tokio runtime once the actor is started.
//! - One process-wide handle exists per process; tests use `With_Emitter` to
//!   build isolated handles instead of `Global`.

use std::sync::{Arc, OnceLock};

use ::Reactor::Actor::ReactorHandle::ReactorHandle;
use ::Reactor::Actor::Spawn::spawn;
use ::Reactor::Latest::Latest;
use once_cell::sync::OnceCell as SharedOnceCell;
use serde_json::Value;
use tauri::AppHandle;
use tokio::sync::{Mutex as AsyncMutex, OnceCell, oneshot};

use super::{
	Actor::NotificationProgressActor,
	Command::Command,
	Config::Configuration,
	Event::Event,
	Outcome::{
		BeginOutcome,
		CancelOutcome,
		EndOutcome,
		ShutdownOutcome,
		UpdateOutcome,
	},
	Status::Status,
};

/// Renderer emitter used by the actor sink.
pub type Emitter = Arc<dyn Fn(&str, Value) + Send + Sync>;

/// Monotonic milliseconds since the first call in this process.
fn NowMillis() -> u64 {
	static Origin: OnceLock<Hosted::Time::System_Clock::System_Clock> = OnceLock::new();

	u64::try_from(
		Origin
			.get_or_init(Hosted::Time::System_Clock::System_Clock::New)
			.Uptime()
			.as_millis(),
	)
	.unwrap_or(u64::MAX)
}

/// Cheaply cloneable handle to the lazily started notification/progress actor.
#[derive(Clone)]
pub struct Handle {
	/// Latest immutable status snapshot.
	Status: Latest<Arc<Status>>,

	/// Handle to the lazily started actor, shared across clones.
	Actor: Arc<OnceCell<ReactorHandle<Command>>>,

	/// Async gate that orders write commands issued through this handle.
	WriteGate: Arc<AsyncMutex<()>>,

	/// Bounds and coalescing policy applied when the actor starts.
	Config: Configuration,

	/// Renderer emitter owned by the actor sink.
	Emitter: Emitter,
}

impl Handle {
	/// Creates a handle bound to `ApplicationHandle`, emitting through
	/// `IPC::SkyEmit::LogSkyEmit`.
	pub fn For_App(ApplicationHandle: AppHandle) -> Self {
		let Emitter: Emitter =
			Arc::new(move |Channel: &str, Payload: Value| {
				let _ = crate::IPC::SkyEmit::LogSkyEmit(
					&ApplicationHandle,
					Channel,
					Payload,
				);
			});

		Self::With_Emitter(Configuration::default(), Emitter)
	}

	/// Creates a handle with explicit `Configuration` and renderer `Emitter`.
	pub fn With_Emitter(Config: Configuration, Emitter: Emitter) -> Self {
		Self {
			Status: Latest::new(Arc::new(Status::default())),

			Actor: Arc::new(OnceCell::new()),

			WriteGate: Arc::new(AsyncMutex::new(())),

			Config,

			Emitter,
		}
	}

	/// Process-wide handle bound to the application handle on first use.
	pub fn Global(ApplicationHandle: &AppHandle) -> &'static Self {
		static GlobalHandle: SharedOnceCell<Handle> = SharedOnceCell::new();

		GlobalHandle.get_or_init(|| Self::For_App(ApplicationHandle.clone()))
	}

	/// Runs `Access` with the latest immutable status snapshot.
	pub fn Read<R>(&self, Access: impl FnOnce(&Status) -> R) -> R {
		let Current = self.Status.borrow();

		Access(&**Current)
	}

	/// Returns a cheap `Arc` clone of the latest immutable status snapshot.
	pub fn Snapshot_Status(&self) -> Arc<Status> {
		Arc::clone(&*self.Status.borrow())
	}

	/// Starts one notification progress item.
	pub async fn Begin(
		&self,

		ID: String,

		Title: String,

		Cancellable: bool,
	) -> Option<BeginOutcome> {
		self.Dispatch_Write(|Reply| {
			Command::Begin { ID, Title, Cancellable, Now: NowMillis(), Reply }
		})
		.await
	}

	/// Reports progress for one notification progress item.
	pub async fn Update(
		&self,

		ID: String,

		Message: String,

		Increment: f64,
	) -> Option<UpdateOutcome> {
		self.Dispatch_Write(|Reply| {
			Command::Update { ID, Message, Increment, Now: NowMillis(), Reply }
		})
		.await
	}

	/// Ends one notification progress item, flushing any pending update.
	pub async fn End(&self, ID: String) -> Option<EndOutcome> {
		self.Dispatch_Write(|Reply| {
			Command::End { ID, Now: NowMillis(), Reply }
		})
		.await
	}

	/// Cancels one notification progress item, flushing any pending update.
	pub async fn Cancel(&self, ID: String) -> Option<CancelOutcome> {
		self.Dispatch_Write(|Reply| {
			Command::Cancel { ID, Now: NowMillis(), Reply }
		})
		.await
	}

	/// Clears all active state and closes the actor to writes.
	pub async fn Shutdown(&self) -> Option<ShutdownOutcome> {
		self.Dispatch_Write(|Reply| Command::Shutdown { Reply }).await
	}

	/// Serializes one write through the ordering gate, sends the command built
	/// from `Build` to the actor and waits for its reply.
	async fn Dispatch_Write<R>(
		&self,

		Build: impl FnOnce(oneshot::Sender<R>) -> Command,
	) -> Option<R>
	where
		R: Send + 'static, {
		let _Gate = self.WriteGate.lock().await;

		let Actor = self.Actor().await;

		let (Reply, Applied) = oneshot::channel();

		if Actor.send(Build(Reply)).await.is_err() {
			dev_log!(
				"notification",
				"warn: [NotificationProgressActor] actor is not accepting \
				 commands; write skipped"
			);

			return None;
		}

		Applied.await.ok()
	}

	/// Returns the actor handle, starting the actor on first use.
	async fn Actor(&self) -> &ReactorHandle<Command> {
		let Configuration = self.Config;

		let Status = self.Status.clone();

		let ActorRef = Arc::clone(&self.Actor);

		let Emitter = Arc::clone(&self.Emitter);

		self.Actor
			.get_or_init(move || {
				async move {
					let (Actor, _Task) = spawn(
						NotificationProgressActor::new(Configuration, Status),

						Configuration.CommandCapacity,

						move |Event:Event| {
							match Event {
								Event::Emit { Channel, Payload, .. } => {
									(&*Emitter)(Channel, Payload);
								},

								Event::ArmFlush { ID, Generation, After } => {
									let ActorRef = Arc::clone(&ActorRef);

									Hosted::Execution::Spawn::Owned(Hosted::Execution::Lane::ExecutionLane::Background, async move {
										tokio::time::sleep(After).await;

										if let Some(Actor) = ActorRef.get() {
											// swallow-policy: justified: actor
											// command send after shutdown is an
											// expected failure
											let _ = Actor
												.send(Command::FlushDue {
													ID,
													Generation,
													Now:NowMillis(),
												})
												.await;
										}
									}).expect("Hosted::Execution spawn requires a Tokio runtime");
								},

								Event::Shutdown { .. } => {},
							}
						},
					);

					Actor
				}
			})
			.await
	}
}

use crate::dev_log;