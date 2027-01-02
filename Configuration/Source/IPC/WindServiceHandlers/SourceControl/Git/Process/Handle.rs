//! # LibraryMountain::IPC::WindServiceHandlers::SourceControl::Git::Process::Handle: cloneable handle to the git process actor
//!
//! ## Contract
//!
//! - `Handle::new()` / `Handle::With_Limits` construct the handle synchronously
//!   without spawning; the actor starts lazily on the first async command.
//! - Low-level commands (`Begin`, `Started`, `Complete`, `Cancel`,
//!   `Cancel_Token`, `Snapshot`, `Shutdown`) send one typed command to the
//!   bounded actor mailbox and await its reply. The single actor task is the
//!   only owner of lifecycle state, so an awaited command is visible to the
//!   next command and to the published status.
//! - `Read` / `Snapshot_Status` read the latest immutable `Arc<Status>` without
//!   taking a lock.
//! - `Execute` is the drop-in `RunGit` backend: it mints a fresh token, sends
//!   `Begin` under one total deadline (`Limits::ExecTimeout`, covering queue
//!   wait and execution), binds the cancellation target in the caller's task
//!   context, spawns one worker that owns the child process and awaits its
//!   result. The worker reports `Started`/`Complete` back through the actor.
//! - A worker selects on the cancellation receiver, its deadline and the owned
//!   `Hosted::Process::Child::Child`; cancellation or the deadline terminates the
//!   child's whole tree, and dropping the worker future drops the owned child,
//!   which kills and reaps its tree. Cancellation and timeout therefore kill
//!   the subprocess without the actor performing I/O in `handle`.
//!
//! ## Limits
//!
//! - The actor task is detached: it ends when every handle clone is dropped and
//!   queued commands drain; dropping the last handle also drops every entry's
//!   cancellation signal, which cancels workers and kills their children.
//! - Worker tasks are bounded by `MaxInFlight` (admitted by the actor); each
//!   one owns its child handle for its whole lifetime.
//! - The handle must be used inside a Tokio runtime once the actor is started.
//! - On cancellation the worker returns `Ok((-1, "", ""))`, matching the legacy
//!   killed-process exit code path; on timeout it returns the legacy `"git exec
//!   timed out after <N>s: git <args>"` error.

/// Cheaply cloneable handle to the lazily started git process actor.
#[derive(Clone)]
pub struct Handle {
	/// Latest immutable status snapshot.
	Status: Latest<Arc<Status>>,

	/// Handle to the lazily started actor, shared across clones.
	Actor: Arc<OnceCell<ReactorHandle<Command>>>,

	/// Bounds applied when the actor starts and by `Execute`.
	Limits: Limits,

	/// Monotonic token source shared across clones; tokens are never reused.
	NextToken: Arc<AtomicU64>,
}

impl Handle {
	/// Creates a handle with the default bounds.
	pub fn new() -> Self { Self::With_Limits(Limits::default()) }

	/// Creates a handle whose actor applies `Limits` when it starts.
	pub fn With_Limits(Limits: Limits) -> Self {
		Self {
			Status: Latest::new(Arc::new(Status::default())),

			Actor: Arc::new(OnceCell::new()),

			Limits,

			NextToken: Arc::new(AtomicU64::new(1)),
		}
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

	/// Sends `Begin` for `Token` and returns the reply receiver without
	/// waiting, so callers (and tests) can observe a deferred admission.
	pub async fn Begin_With_Reply(
		&self,

		Token: u64,

		OperationID: &str,

		Repo: Option<&str>,
	) -> Option<oneshot::Receiver<BeginOutcome>> {
		let Actor = self.Actor().await.clone();

		let (Reply, Outcome) = oneshot::channel();

		if Actor
			.send(Command::Begin {
				Token,

				OperationID: OperationID.to_string(),

				Repo: Repo.map(str::to_string),

				Reply,
			})
			.await
			.is_err()
		{
			return None;
		}

		Some(Outcome)
	}

	/// Requests admission for `Token` and awaits the (possibly deferred)
	/// outcome.
	pub async fn Begin(
		&self,

		Token: u64,

		OperationID: &str,

		Repo: Option<&str>,
	) -> Option<BeginOutcome> {
		self.Begin_With_Reply(Token, OperationID, Repo).await?.await.ok()
	}

	/// Records the spawned PID for `Token`/`Generation`.
	pub async fn Started(
		&self,

		Token: u64,

		Generation: u64,

		PID: u32,
	) -> Option<StartedOutcome> {
		let Actor = self.Actor().await.clone();

		let (Reply, Applied) = oneshot::channel();

		if Actor
			.send(Command::Started { Token, Generation, PID, Reply })
			.await
			.is_err()
		{
			return None;
		}

		Applied.await.ok()
	}

	/// Reports the worker's terminal outcome for `Token`/`Generation`.
	pub async fn Complete(
		&self,

		Token: u64,

		Generation: u64,

		Outcome: WorkerOutcome,
	) -> Option<CompleteOutcome> {
		let Actor = self.Actor().await.clone();

		let (Reply, Applied) = oneshot::channel();

		if Actor
			.send(Command::Complete { Token, Generation, Outcome, Reply })
			.await
			.is_err()
		{
			return None;
		}

		Applied.await.ok()
	}

	/// Cancels every tracked invocation sharing `OperationID`.
	pub async fn Cancel(&self, OperationID: &str) -> Option<CancelOutcome> {
		let Actor = self.Actor().await.clone();

		let (Reply, Outcome) = oneshot::channel();

		if Actor
			.send(Command::Cancel {
				OperationID: OperationID.to_string(),

				Reply,
			})
			.await
			.is_err()
		{
			return None;
		}

		Outcome.await.ok()
	}

	/// Cancels one actor token.
	pub async fn Cancel_Token(&self, Token: u64) -> Option<CancelTokenOutcome> {
		let Actor = self.Actor().await.clone();

		let (Reply, Outcome) = oneshot::channel();

		if Actor.send(Command::Cancel_Token { Token, Reply }).await.is_err() {
			return None;
		}

		Outcome.await.ok()
	}

	/// Captures every tracked invocation in arrival order.
	pub async fn Snapshot(&self) -> Option<ProcessSnapshot> {
		let Actor = self.Actor().await.clone();

		let (Reply, Taken) = oneshot::channel();

		if Actor.send(Command::Snapshot { Reply }).await.is_err() {
			return None;
		}

		Taken.await.ok()
	}

	/// Closes the actor to new invocations and signals tracked work.
	pub async fn Shutdown(&self) -> Option<ShutdownOutcome> {
		let Actor = self.Actor().await.clone();

		let (Reply, Closed) = oneshot::channel();

		if Actor.send(Command::Shutdown { Reply }).await.is_err() {
			return None;
		}

		Closed.await.ok()
	}

	/// Runs one `git` invocation through the actor and returns `(exit_code,
	/// stdout, stderr)` like the legacy `RunGit::Fn`.
	///
	/// # Errors
	///
	/// Returns an error string when the actor is closed or overloaded, when
	/// spawning or waiting fails, or when the total deadline expires.
	pub async fn Execute(
		&self,

		OperationID: &str,

		Args: &[String],

		CWD: Option<&str>,
	) -> Result<(i32, String, String), String> {
		dev_log!(
			"git",
			"[Git] exec-begin op={} cwd={} Arguments=[{}]",
			OperationID,
			CWD.unwrap_or("<inherit>"),
			Args.join(" ")
		);

		let Token = self.NextToken.fetch_add(1, Ordering::Relaxed);

		let Clock = Hosted::Time::System_Clock::System_Clock::New();

		let Deadline = Clock.Uptime().saturating_add(self.Limits.ExecTimeout);

		let Actor = self.Actor().await.clone();

		let (Reply, Admission) = oneshot::channel();

		if Actor
			.send(Command::Begin {
				Token,

				OperationID: OperationID.to_string(),

				Repo: CWD.map(str::to_string),

				Reply,
			})
			.await
			.is_err()
		{
			dev_log!("git", "[Git] exec-actor-closed op={}", OperationID);

			return Err(
				"git process actor is not accepting commands".to_string()
			);
		}

		let Admission = match tokio::time::timeout(
			Deadline.saturating_sub(Clock.Uptime()),
			Admission,
		)
		.await
		{
			Ok(Ok(Outcome)) => Outcome,

			Ok(Err(_)) => {
				return Err(
					"git process actor dropped the admission reply".to_string()
				);
			},

			Err(_) => {
				// The invocation may have been queued or admitted while the
				// deadline expired; cancel the exact token either way.
				let _ = self.Cancel_Token(Token).await;

				let Seconds = self.Limits.ExecTimeout.as_secs();

				dev_log!(
					"git",
					"warn: [Git] exec-timeout op={} Arguments=[{}] after {}s - subprocess killed",
					OperationID,
					Args.join(" "),
					Seconds
				);

				return Err(format!(
					"git exec timed out after {}s: git {}",
					Seconds,
					Args.join(" ")
				));
			},
		};

		let (Generation, CancelRx) = match Admission {
			BeginOutcome::Admitted { Generation, Cancel, .. } => {
				(Generation, Cancel)
			},

			BeginOutcome::Cancelled { .. } => {
				dev_log!(
					"git",
					"[Git] exec-cancelled-queued op={}",
					OperationID
				);

				return Ok((-1, String::new(), String::new()));
			},

			BeginOutcome::Closed => {
				return Err("git process actor is closed".to_string());
			},

			BeginOutcome::Duplicate => {
				return Err(
					"git process actor refused a duplicate operation token"
						.to_string(),
				);
			},

			BeginOutcome::Overloaded { MaxInFlight, MaxQueue } => {
				return Err(format!(
					"git process overloaded: {} in flight, {} queued",
					MaxInFlight, MaxQueue
				));
			},
		};

		// Bind in the caller's task context: the worker is a fresh Tokio task
		// and does not inherit the request task-local `CurrentRequest`, so a
		// `Cancel` envelope could not reach `git:cancel` if the worker bound
		// it.
		crate::IPC::Cancellation::BindCurrent::Fn(
			crate::IPC::Cancellation::State::Target::Enum::Git(
				OperationID.to_string(),
			),
		);

		let (DoneTx, DoneRx) = oneshot::channel();

		// swallow-policy: justified: detached teardown task spawn; failure to
		// spawn is safe to ignore during cleanup
		let _ = Hosted::Execution::Spawn::Owned(
			Hosted::Execution::Lane::ExecutionLane::Background,
			Worker {
				Actor,

				Token,

				Generation,

				OperationID: OperationID.to_string(),

				Args: Args.to_vec(),

				CWD: CWD.map(str::to_string),

				Deadline,

				Clock,

				Timeout: self.Limits.ExecTimeout,

				CancelRx,

				Done: DoneTx,
			}
			.Run(),
		);

		match DoneRx.await {
			Ok(Result) => Result,

			Err(_) => {
				Err("git process worker terminated unexpectedly".to_string())
			},
		}
	}

	/// Returns the actor handle, starting the actor on first use.
	async fn Actor(&self) -> &ReactorHandle<Command> {
		self.Actor
			.get_or_init(|| {
				async {
					let Limits = self.Limits;

					let (Actor, _Task) = spawn(
						GitProcessActor::new(Limits, self.Status.clone()),
						Limits.CommandCapacity,
						|_Event: super::Event::Event| {},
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

/// One spawned worker task that owns the `git` child process for one token.
struct Worker {
	/// Clone of the actor handle used to report `Started`/`Complete`.
	Actor: ReactorHandle<Command>,

	/// Actor token of this invocation.
	Token: u64,

	/// Actor generation of this invocation.
	Generation: u64,

	/// Wire operation id used only for logs.
	OperationID: String,

	/// Arguments passed to `git`.
	Args: Vec<String>,

	/// Working directory text, resolved inside the worker.
	CWD: Option<String>,

	/// Absolute monotonic deadline shared with admission.
	Deadline: Duration,

	/// Clock the deadline is read on.
	Clock: Hosted::Time::System_Clock::System_Clock,

	/// Original total timeout used in timeout messages.
	Timeout: Duration,

	/// Cancellation receiver fired by the actor on cancel/shutdown.
	CancelRx: oneshot::Receiver<()>,

	/// Caller result channel.
	Done: oneshot::Sender<Result<(i32, String, String), String>>,
}

impl Worker {
	/// Runs the subprocess to completion, cancellation or deadline and reports
	/// the terminal outcome to the actor exactly once.
	async fn Run(self) {
		let Worker {
			Actor,

			Token,

			Generation,

			OperationID,

			Args,

			CWD,

			Deadline,

			Clock,

			Timeout,

			mut CancelRx,

			Done,
		} = self;

		let WorkingDir = CWD
			.as_deref()
			.map(ResolveCWD)
			.unwrap_or_else(|| std::env::current_dir().unwrap_or_default());

		let mut Child = match Hosted::Process::Spawn::Live(
			&Hosted::Process::Specification::Specification::New("git")
				.With_Arguments(Args.clone())
				.With_WorkingDirectory(WorkingDir.as_path())
				.With_Stdout(Hosted::Process::Output::Output::Capture)
				.With_Stderr(Hosted::Process::Output::Output::Capture)
				.With_OutputLimit(usize::MAX),
			Hosted::Platform::Process::Ownership::Policy::Enum::Owned,
			None,
		) {
			Ok(Child) => Child,

			Err(Error) => {
				dev_log!(
					"git",
					"[Git] exec-spawn-fail op={} Arguments=[{}] error={}",
					OperationID,
					Args.join(" "),
					Error
				);

				let (Reply, _Ignored) = oneshot::channel();

				let _ = Actor
					.send(Command::Complete {
						Token,

						Generation,

						Outcome: WorkerOutcome::SpawnFailed,

						Reply,
					})
					.await;

				let _ = Done.send(Err(format!("git spawn failed: {}", Error)));

				return;
			},
		};

		let PID = Child.PID();

		let (Reply, Started) = oneshot::channel();

		if Actor
			.send(Command::Started { Token, Generation, PID, Reply })
			.await
			.is_err()
		{
			drop(Child);

			let _ = Done.send(Ok((-1, String::new(), String::new())));

			return;
		}

		match Started.await {
			Ok(StartedOutcome::Recorded) => {},

			Ok(StartedOutcome::CancelNow)
			| Ok(StartedOutcome::Stale)
			| Err(_) => {
				// Cancellation was requested before the PID arrived, or the
				// actor no longer tracks this token: dropping the owned child
				// kills its tree and reaps it, then report cancellation once.
				drop(Child);

				let (Reply, _Ignored) = oneshot::channel();

				let _ = Actor
					.send(Command::Complete {
						Token,

						Generation,

						Outcome: WorkerOutcome::Cancelled,

						Reply,
					})
					.await;

				let _ = Done.send(Ok((-1, String::new(), String::new())));

				return;
			},
		}

		// The wait future borrows the owned child; cancellation or the deadline
		// terminates its tree explicitly, and dropping the worker future drops
		// the child, which kills and reaps the owned tree.
		let Outcome = {
			let Finished = {
				let Wait = Child.Wait();

				tokio::pin!(Wait);

				tokio::select! {
					biased;

					_ = &mut CancelRx => None,

					Settled = tokio::time::timeout(
						Deadline.saturating_sub(Clock.Uptime()),

						&mut Wait,
					) => {
						Some(Settled)
					},
				}
			};

			match Finished {
				None => {
					Child.Terminate();

					let _ = Done.send(Ok((-1, String::new(), String::new())));

					WorkerOutcome::Cancelled
				},

				Some(Ok(Ok(Settled))) => {
					let ExitCode = Settled.ExitCode.unwrap_or(-1);

					let Stdout = Settled.Stdout.Text();

					let Stderr = Settled.Stderr.Text();

					dev_log!(
						"git",
						"[Git] exec-done op={} Arguments=[{}] exit={} stdout={}B stderr={}B",
						OperationID,
						Args.join(" "),
						ExitCode,
						Stdout.len(),
						Stderr.len()
					);

					let _ = Done.send(Ok((ExitCode, Stdout, Stderr)));

					WorkerOutcome::Exited { ExitCode }
				},

				Some(Ok(Err(Error))) => {
					Child.Terminate();

					// swallow-policy: justified: oneshot result send; a dropped
					// receiver is an expected failure
					let _ =
						Done.send(Err(format!("git wait failed: {}", Error)));

					WorkerOutcome::WaitFailed
				},

				Some(Err(_)) => {
					Child.Terminate();

					dev_log!(
						"git",
						"warn: [Git] exec-timeout op={} Arguments=[{}] after {}s - subprocess killed",
						OperationID,
						Args.join(" "),
						Timeout.as_secs()
					);

					let _ = Done.send(Err(format!(
						"git exec timed out after {}s: git {}",
						Timeout.as_secs(),
						Args.join(" ")
					)));

					WorkerOutcome::TimedOut
				},
			}
		};

		let (Reply, _Ignored) = oneshot::channel();

		let _ = Actor
			.send(Command::Complete { Token, Generation, Outcome, Reply })
			.await;
	}
}

use std::{
	sync::{
		Arc,
		atomic::{AtomicU64, Ordering},
	},
	time::Duration,
};

use ::Reactor::Actor::ReactorHandle::ReactorHandle;
use ::Reactor::Actor::Spawn::spawn;
use ::Reactor::Latest::Latest;
use tokio::sync::{OnceCell, oneshot};

use super::{
	Actor::GitProcessActor,
	Command::Command,
	Limits::Limits,
	Outcome::{
		BeginOutcome,
		CancelOutcome,
		CancelTokenOutcome,
		CompleteOutcome,
		ShutdownOutcome,
		StartedOutcome,
		WorkerOutcome,
	},
	Snapshot::Snapshot as ProcessSnapshot,
	Status::Status,
};
use crate::{
	IPC::WindServiceHandlers::SourceControl::Git::Shared::ResolveCWD::Fn as ResolveCWD,
	dev_log,
};
