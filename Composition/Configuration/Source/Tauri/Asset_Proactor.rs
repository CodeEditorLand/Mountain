//! # MountainComposition::Tauri::Asset_Proactor: completion-driven, cancellable asset materialization
//!
//! ## Contract
//!
//! - One single-owner `Reactor` session owns the in-flight operations, live
//!   materialization jobs, session generation, counters, bounded per-file and
//!   per-job outcome ledgers and the `Latest<Arc<Snapshot>>` view. Readers call
//!   `Handle::Snapshot()` / `Handle::Subscribe()` (lock-free); writers call the
//!   async `Handle` methods, which map 1:1 to typed `Command`s and await a
//!   typed reply. The actor loop never blocks: planning, every file copy and
//!   the embed stage each run on `tokio::task::spawn_blocking` as an
//!   `Operations` entry.
//! - `Handle::Plan(Base)` returns the pure `Asset_Plan::Plan` (the same
//!   `Plan::Of` the synchronous `Materialize_Static_Application_At::Fn` uses)
//!   without writing anything. `Handle::Materialize(Base)` / `Handle::Run(Base,
//!   Mode)` run one job and await its typed `Report` or `Failure`;
//!   `Handle::Submit(Base, Mode)` admits a detached job and returns its job id
//!   immediately for `Cancel`/`Snapshot` observation.
//! - `Mode::Materialize` copies every planned file and then runs the existing
//!   `Embedded_Assets::Run` (prune stale files, validate expected destinations,
//!   write `Target/asset-manifest.json` change-gated). It is the asynchronous
//!   equivalent of `Materialize_Static_Application_At::Fn`. `Mode::Copy` runs
//!   only the per-file copy stage.
//! - Single-flight: `Start`/`Submit` requests with the same `(Base, Mode)` join
//!   the live job for that key and share its outcome; a cancelling or failing
//!   job is never joined. Distinct bases, modes or generations never share
//!   work.
//! - Bounded worker lanes: `Lane::Copy` admits at most `Options::Copy_Workers`
//!   concurrent per-file copies (programmatic default 4; `From_Env` resolves
//!   the memory-aware `Hosted::Execution::Worker` Asset budget with the
//!   `LAND_ASSET_WORKERS` override); `Lane::Stage` admits at most
//!   `Options::Stage_Workers` concurrent plan/embed operations (default 1). On
//!   top, `Operations` is built with `Copy_Workers + Stage_Workers` permits. At
//!   most `Options::Max_Jobs` jobs are live (default 4) and a plan larger than
//!   `Options::Max_Files` (default 250 000) is refused as a typed `Failure`
//!   before anything is copied. Admission never waits: a full lane, job bound
//!   or closed runtime is a counted, typed `Rejected` refusal.
//! - Incremental and atomic: each file copy is `Asset_Plan::Copy_File`, which
//!   skips an unchanged destination (same size and modified time), replaces a
//!   stale destination of another kind, and writes through a unique sibling
//!   temporary file (copy, explicit source mtime) renamed over the destination.
//!   Re-running a job over an unchanged tree reports `Copied == 0` and every
//!   file `Skipped_Unchanged`.
//! - Every admitted operation is a `Reactor::Operation::Operations` entry with
//!   a generational `RequestKey` and a total deadline (`Options::Timeout`,
//!   applied to the plan, to each single file copy, and to the embed stage). A
//!   copy that settles `Failed` stops the job from dispatching further files;
//!   already in-flight copies are allowed to settle so the job's report is
//!   complete. The job then settles `Failed`; a `Timed_Out` operation settles
//!   the job `Timed_Out`.
//! - Cancellation: `Handle::Cancel(Job)` stops dispatching pending files,
//!   counts them `Abandoned`, asks `Operations` to cancel every in-flight
//!   operation of the job and settles the job `Cancelled` once those
//!   completions arrive. `Handle::Invalidate()` increments the session
//!   generation, drains every live job (waiters receive a typed `Invalidated`
//!   failure), cancels every in-flight operation and publishes the new
//!   generation; late completions are recorded as `Stale` and never applied.
//!   Handle drop and `Shutdown` do the same supersede, then drop the
//!   `Operations` handle, abort the forwarding proactor and release the stored
//!   self-handle so the actor task drains and ends. `Drop` uses `try_current()`
//!   and never panics.
//! - Outcomes are a closed vocabulary (`Record_Kind` for jobs and stages,
//!   `File_Outcome_Kind` for files); every settled file and every settled job
//!   is appended to its `Ring` bounded by `Options::Ledger` (default 128) and
//!   `Options::Job_Ledger` (default 32); evictions are counted. Counters cover
//!   jobs, files, bytes, stages, coalesced, rejected, stale and invalidated.
//!   Events mirror transitions through the actor `Outbox`: `Planned`,
//!   `Started`, `Coalesced`, `File_Settled`, `Stage_Started`, `Settled`,
//!   `Stale`, `Rejected`, `Invalidated`, `Shutdown`.
//! - Opt-in: the module exists only behind the `Reactor` Cargo feature
//!   (forwarded by `Element/Mountain`'s `ReactorBackend` umbrella in -reactor
//!   profiles) and `Materialize_Static_Application_At::Fn` routes through it
//!   only when `LAND_REACTOR_ASSETS` is truthy
//!   (`1`/`true`/`on`/`yes`/`enabled`) and the caller is not already inside a
//!   Tokio runtime. Off by default, so the synchronous loop (which shares
//!   `Asset_Plan`) stays the default path and the build script keeps its
//!   synchronous contract.
//!
//! ## Limits
//!
//! - `Start` requires a Tokio runtime context (it spawns the actor and the
//!   forwarding proactor), exactly like `Actor::spawn`. `Snapshot()` and
//!   `is_closed()` need no runtime.
//! - Cancellation is cooperative at operation boundaries: `Operations::cancel`
//!   and a deadline settle the entry and release its permit immediately, but an
//!   already-running blocking copy/plan/embed task is not preempted; it
//!   finishes its current unit of work and its late result is discarded.
//! - `Options::Timeout` bounds one operation, not the whole job: a job of many
//!   files each completing within the deadline is not cut off. A whole-job
//!   deadline would need a timer owner and is deferred.
//! - The bounded ledgers keep per-file / per-job outcome summaries, not file
//!   contents; the full `Report.Files` is returned to the waiting caller (and
//!   is bounded by `Options::Max_Files`).
//! - Dropping the last `Handle` outside a Tokio runtime sends `Shutdown` with
//!   `try_send` (best effort); if the mailbox is full the actor drains the
//!   queued commands and ends when the runtime is torn down.
//! - `Handle::Submit` returns the job id but does not retain finished reports:
//!   detached jobs are observed through `Snapshot`/`Subscribe`/the event sink
//!   and the bounded job ledger.

use std::{
	collections::VecDeque,
	path::{Path, PathBuf},
	sync::{Arc, Mutex},
	time::Duration,
};

use bbtree::unsync::BBTreeMap;
use ::Reactor::{
	Actor::{
		Outbox,
		Proactor as ProactorTrait,
		Reactor as ReactorTrait,
		ReactorHandle,
		spawn,
	},
	Completion,
	Latest,
	Operations,
	Outcome as Operation_Outcome,
	RequestKey,
	Ring,
	SubmitError,
	spawn_operations,
};
use tokio::sync::oneshot;

pub use super::Asset_Plan::{File as Planned_File, Plan, Skip as Skip_Reason};
use super::Asset_Plan::Copy_Outcome;

/// Which stages of the materialization one job runs.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Mode {
	/// Copy every planned file only; no prune, validation or manifest.
	Copy,

	/// Copy every planned file, then prune/validate/manifest through the
	/// existing `Embedded_Assets::Run` (the `Materialize_Static_Application_At`
	/// contract).
	Materialize,
}

impl Mode {
	/// The spelling used in ledger rows and messages.
	pub fn As_Str(self) -> &'static str {
		match self {
			Mode::Copy => "Copy",

			Mode::Materialize => "Materialize",
		}
	}
}

/// The bounded worker lane one operation runs on.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Lane {
	/// One per-file copy (`Options::Copy_Workers` concurrent operations).
	Copy,

	/// A plan walk or the embed/prune/manifest stage
	/// (`Options::Stage_Workers` concurrent operations).
	Stage,
}

impl Lane {
	/// The spelling used in capacity messages.
	pub fn As_Str(self) -> &'static str {
		match self {
			Lane::Copy => "Copy",

			Lane::Stage => "Stage",
		}
	}
}

/// The job phase published in `Job_View`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Phase {
	/// The plan walk is in flight.
	Planning,

	/// Per-file copies are pending or in flight.
	Copying,

	/// Every file settled; the embed stage is awaiting dispatch or in flight.
	Embedding,

	/// Terminal (only visible while a job is being finalized).
	Settled,
}

/// Closed outcome vocabulary of one job or stage ledger row and of
/// `Failure::Kind`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Record_Kind {
	/// The job returned `Ok(Report)` / the stage succeeded.
	Completed,

	/// The job or stage failed (copy error, embed error, plan refusal,
	/// oversized plan).
	Failed,

	/// The job was cancelled or a stage settled `Cancelled`.
	Cancelled,

	/// The job or stage exceeded `Options::Timeout`.
	Timed_Out,

	/// A live job or operation was superseded by `Invalidate` or `Shutdown`.
	Invalidated,

	/// A completion arrived for an operation key or generation no longer
	/// live.
	Stale,

	/// An admission was refused by a bound, a lane or shutdown.
	Rejected,
}

/// Closed per-file outcome vocabulary.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum File_Outcome_Kind {
	/// The file was written from its source.
	Copied,

	/// The destination already matched size and modified time.
	Skipped_Unchanged,

	/// The copy failed; `Message` names the source, destination and error.
	Failed,

	/// The in-flight copy was cancelled.
	Cancelled,

	/// The in-flight copy exceeded `Options::Timeout`.
	Timed_Out,

	/// The in-flight copy was superseded by `Invalidate` or `Shutdown`.
	Invalidated,

	/// A completion arrived for a file operation no longer live.
	Stale,

	/// The file was planned but never dispatched because its job stopped
	/// early (counted in `Counters::Files_Abandoned` / `Report::Abandoned`).
	Abandoned,
}

/// Per-file outcome of one settled copy operation.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct File_Record {
	/// Index of the file in the plan's sorted `Files` list.
	pub Index: usize,

	/// Slash-normalized destination relative to `Target/frontend`.
	pub Destination: String,

	/// Source file path.
	pub Source: PathBuf,

	/// How the file settled.
	pub Outcome: File_Outcome_Kind,

	/// Source byte length (bytes copied or skipped).
	pub Bytes: u64,

	/// Failure/cancellation detail for non-success rows.
	pub Message: Option<String>,
}

/// Typed result of one materialization job.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Report {
	/// `Base` the job ran for.
	pub Base: PathBuf,

	/// Stage mode the job ran.
	pub Mode: Mode,

	/// `Plan::Skipped` reason when the job did nothing.
	pub Skipped: Option<Skip_Reason>,

	/// Per-file outcomes of settled copy operations, sorted by `Destination`.
	pub Files: Vec<File_Record>,

	/// Files written from a source.
	pub Copied: usize,

	/// Files skipped because the destination already matched.
	pub Skipped_Unchanged: usize,

	/// Files whose copy failed.
	pub Failed: usize,

	/// In-flight copies settled `Cancelled`.
	pub Cancelled: usize,

	/// In-flight copies settled `Timed_Out`.
	pub Timed_Out: usize,

	/// Planned files never dispatched because the job stopped early.
	pub Abandoned: usize,

	/// Bytes written by this job.
	pub Bytes_Copied: u64,

	/// Bytes left untouched because unchanged.
	pub Bytes_Skipped: u64,

	/// Summary of the `Embedded_Assets` stage for `Mode::Materialize`.
	pub Embedded: Option<super::Embedded_Assets::Summary>,
}

impl Report {
	/// An empty report with zero counters (used for refusals before a job
	/// exists).
	pub fn Empty() -> Self {
		Report {
			Base: PathBuf::new(),

			Mode: Mode::Materialize,

			Skipped: None,

			Files: Vec::new(),

			Copied: 0,

			Skipped_Unchanged: 0,

			Failed: 0,

			Cancelled: 0,

			Timed_Out: 0,

			Abandoned: 0,

			Bytes_Copied: 0,

			Bytes_Skipped: 0,

			Embedded: None,
		}
	}
}

/// Typed refusal or failure of one plan or materialization request.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Failure {
	/// Closed failure class (also used by the job ledger).
	pub Kind: Record_Kind,

	/// Human-readable detail naming the failing path or stage.
	pub Message: String,

	/// Everything observed before the failure (partial report).
	pub Report: Report,
}

impl Failure {
	/// A refusal that happened before any job state existed.
	fn Refused(Kind: Record_Kind, Message: String) -> Self {
		Failure { Kind, Message, Report: Report::Empty() }
	}
}

impl std::fmt::Display for Failure {
	fn fmt(&self, Formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		Formatter.write_str(&self.Message)
	}
}

impl std::error::Error for Failure {}

/// One bounded per-file outcome-ledger row.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Record {
	/// Job the file belonged to (`0` for a stale completion of no live job).
	pub Job: u64,

	/// Session generation the operation was admitted under.
	pub Generation: u64,

	/// Generational key of the settled copy operation.
	pub Op: RequestKey,

	/// Slash-normalized destination relative to `Target/frontend`.
	pub Destination: String,

	/// Source file path.
	pub Source: PathBuf,

	/// How the file settled.
	pub Outcome: File_Outcome_Kind,

	/// Source byte length.
	pub Bytes: u64,

	/// Failure/cancellation detail for non-success rows.
	pub Message: Option<String>,
}

/// One bounded job outcome-ledger row.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Job_Record {
	/// Monotonic job id.
	pub Job: u64,

	/// `Base` the job ran for.
	pub Base: PathBuf,

	/// Stage mode the job ran.
	pub Mode: Mode,

	/// Session generation the job was admitted under.
	pub Generation: u64,

	/// How the job settled.
	pub Outcome: Record_Kind,

	/// Files in the accepted plan (zero before planning or when skipped).
	pub Files: usize,

	/// Files written from a source.
	pub Copied: usize,

	/// Files skipped unchanged.
	pub Skipped_Unchanged: usize,

	/// Files whose copy failed.
	pub Failed: usize,

	/// Bytes written by the job.
	pub Bytes_Copied: u64,

	/// Failure/cancellation detail for non-success rows.
	pub Message: Option<String>,
}

/// Bounds, lanes and deadline of one asset materialization session.
#[derive(Clone, Debug)]
pub struct Options {
	/// Bounded command mailbox of the session actor (clamped `1..=4096`).
	pub Capacity: usize,

	/// Bounded completion mailbox of the forwarding proactor (clamped
	/// `1..=4096`).
	pub Completion_Capacity: usize,

	/// Maximum concurrent per-file copy operations in `Lane::Copy` (clamped
	/// `1..=Hosted::Execution::Topology::MAX_WORKER_THREADS`).
	pub Copy_Workers: usize,

	/// Maximum concurrent plan/embed operations in `Lane::Stage` (clamped
	/// `1..=Hosted::Execution::Topology::MAX_WORKER_THREADS`).
	pub Stage_Workers: usize,

	/// Maximum live jobs (clamped `1..=16`).
	pub Max_Jobs: usize,

	/// Maximum planned files per job (clamped `1..=1_000_000`).
	pub Max_Files: usize,

	/// Total deadline of one operation: the plan walk, one file copy, or the
	/// embed stage.
	pub Timeout: Duration,

	/// Bounded per-file outcome ledger capacity (`0..=1024`; zero retains
	/// nothing and counts every record as dropped).
	pub Ledger: usize,

	/// Bounded job outcome ledger capacity (`0..=256`; zero retains nothing).
	pub Job_Ledger: usize,
}

impl Default for Options {
	fn default() -> Self {
		Options {
			Capacity: 64,

			Completion_Capacity: 256,

			Copy_Workers: 4,

			Stage_Workers: 1,

			Max_Jobs: 4,

			Max_Files: 250_000,

			Timeout: Duration::from_secs(600),

			Ledger: 128,

			Job_Ledger: 32,
		}
	}
}

impl Options {
	/// Clamp every bound into its documented range.
	fn Normalized(mut self) -> Self {
		self.Capacity = self.Capacity.clamp(1, 4096);

		self.Completion_Capacity = self.Completion_Capacity.clamp(1, 4096);

		self.Copy_Workers = self
			.Copy_Workers
			.clamp(1, Hosted::Execution::Topology::MAX_WORKER_THREADS);

		self.Stage_Workers = self
			.Stage_Workers
			.clamp(1, Hosted::Execution::Topology::MAX_WORKER_THREADS);

		self.Max_Jobs = self.Max_Jobs.clamp(1, 16);

		self.Max_Files = self.Max_Files.clamp(1, 1_000_000);

		self.Ledger = self.Ledger.min(1024);

		self.Job_Ledger = self.Job_Ledger.min(256);

		self
	}

	/// The safe defaults with the copy-worker bound overlaid from
	/// `LAND_ASSET_WORKERS` through the Hosted memory-aware Asset budget
	/// (positive override clamped to CPU parallelism; zero, unset or invalid
	/// uses the adaptive default).
	pub fn From_Env() -> Self {
		let mut Options = Options::default();

		Options.Copy_Workers = Hosted::Execution::Worker::Resolve_Environment(
			Hosted::Execution::Worker::Workload::Asset,
			Hosted::Environment::Typed::ReadLandAssetWorkers(),
		);

		Options
	}
}

/// Lifecycle counters of one session, read into an immutable `Snapshot`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Counters {
	/// Jobs admitted (including coalesced starts onto an existing live job).
	pub Jobs_Submitted: u64,

	/// Jobs that settled `Completed`.
	pub Jobs_Completed: u64,

	/// Jobs that settled `Failed`.
	pub Jobs_Failed: u64,

	/// Jobs cancelled explicitly through `Cancel` and settled `Cancelled`.
	pub Jobs_Cancelled: u64,

	/// Jobs whose plan, file copy or stage exceeded `Options::Timeout`.
	pub Jobs_Timed_Out: u64,

	/// Live jobs superseded by `Invalidate` or `Shutdown`.
	pub Jobs_Invalidated: u64,

	/// Requests that joined an existing live job.
	pub Coalesced: u64,

	/// Requests refused because a lane, the job bound, `Max_Files` or
	/// shutdown refused them.
	pub Rejected: u64,

	/// Files in the accepted plans of admitted jobs.
	pub Files_Planned: u64,

	/// File copy operations admitted to `Operations`.
	pub Files_Submitted: u64,

	/// File copies written.
	pub Files_Copied: u64,

	/// File copies skipped unchanged.
	pub Files_Skipped: u64,

	/// File copies that failed.
	pub Files_Failed: u64,

	/// File copies settled `Cancelled`.
	pub Files_Cancelled: u64,

	/// File copies settled `Timed_Out`.
	pub Files_Timed_Out: u64,

	/// In-flight file copies superseded by `Invalidate` or `Shutdown`.
	pub Files_Invalidated: u64,

	/// Planned files never dispatched because their job stopped early.
	pub Files_Abandoned: u64,

	/// Bytes written by file copies.
	pub Bytes_Copied: u64,

	/// Bytes left untouched because unchanged.
	pub Bytes_Skipped: u64,

	/// Plan/embed stage operations admitted.
	pub Stages_Submitted: u64,

	/// Plan/embed stage operations that completed successfully.
	pub Stages_Completed: u64,

	/// Plan/embed stage operations that failed, timed out or were cancelled.
	pub Stages_Failed: u64,

	/// Completions ignored because their operation key or generation was no
	/// longer live.
	pub Stale: u64,
}

/// One live job as seen through `Handle::Snapshot()` / `Handle::Subscribe()`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Job_View {
	pub Job: u64,

	pub Base: PathBuf,

	pub Mode: Mode,

	pub Generation: u64,

	pub Phase: Phase,

	pub Total_Files: usize,

	pub Settled_Files: usize,

	pub Pending_Files: usize,

	pub In_Flight_Files: usize,

	pub Copied: usize,

	pub Skipped_Unchanged: usize,

	pub Failed: usize,

	pub Bytes_Copied: u64,

	/// Number of callers waiting on this job, including the first.
	pub Waiters: usize,
}

/// Immutable point-in-time view published through `Latest`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Snapshot {
	pub Generation: u64,

	pub Closed: bool,

	pub Jobs_In_Flight: usize,

	pub Files_In_Flight: usize,

	pub Copy_In_Flight: usize,

	pub Stage_In_Flight: usize,

	pub Pending_Files: usize,

	/// Live jobs in deterministic job-id order.
	pub Progress: Vec<Job_View>,

	pub Counters: Counters,

	/// Retained per-file ledger rows, oldest first.
	pub Ledger: Vec<Record>,

	/// Cumulative per-file ledger evictions.
	pub Ledger_Dropped: u64,

	/// Retained job ledger rows, oldest first.
	pub Job_Ledger: Vec<Job_Record>,

	/// Cumulative job ledger evictions.
	pub Job_Ledger_Dropped: u64,

	/// `Operations::metrics()` while the runtime is alive; `None` after
	/// shutdown.
	pub Runtime: Option<::Reactor::MetricsSnapshot>,
}

/// Typed transition event emitted through the actor outbox.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Event {
	/// The plan walk finished; `Files` copy operations will be dispatched.
	Planned { Job: u64, Op: RequestKey, Files: usize, Bytes: u64 },

	/// The first file copy of the job is about to be dispatched.
	Started { Job: u64, Base: PathBuf, Mode: Mode, Files: usize },

	/// A request joined an existing live job.
	Coalesced { Job: u64, Base: PathBuf, Mode: Mode },

	/// One file copy settled.
	File_Settled {
		Job: u64,

		Destination: String,

		Outcome: File_Outcome_Kind,

		Bytes: u64,
	},

	/// The embed stage of a job was admitted.
	Stage_Started { Job: u64, Op: RequestKey, Embed: bool },

	/// A job settled (completed, failed, cancelled, timed out or
	/// invalidated).
	Settled {
		Job: u64,

		Base: PathBuf,

		Mode: Mode,

		Outcome: Record_Kind,

		Copied: usize,

		Skipped_Unchanged: usize,

		Failed: usize,

		Bytes_Copied: u64,

		Message: Option<String>,
	},

	/// A completion arrived for an operation key or generation no longer
	/// live.
	Stale { Op: RequestKey },

	/// An admission was refused by a bound, a lane or shutdown.
	Rejected { Base: PathBuf, Mode: Mode },

	/// Invalidate superseded every live job and bumped the generation.
	Invalidated { Generation: u64, Superseded_Jobs: usize },

	/// Graceful shutdown completed.
	Shutdown { Cancelled_Jobs: usize },
}

/// Typed commands accepted by the session actor.
pub enum Command {
	/// Compute the pure plan for `Base` and reply with it.
	Plan { Base: PathBuf, Reply: oneshot::Sender<Result<Plan, Failure>> },

	/// Admit a job and register the caller as a waiter for its settlement.
	Start {
		Base: PathBuf,

		Mode: Mode,

		Reply: oneshot::Sender<Result<Report, Failure>>,
	},

	/// Admit a detached job and reply with its job id immediately.
	Submit {
		Base: PathBuf,

		Mode: Mode,

		Reply: oneshot::Sender<Result<u64, Failure>>,
	},

	/// Cancel one live job by its job id.
	Cancel { Job: u64, Reply: oneshot::Sender<bool> },

	/// Supersede every live job and bump the session generation.
	Invalidate { Reply: oneshot::Sender<u64> },

	/// Internal completion routed from the forwarding proactor.
	Completed(Completion<Task_Result, String>),

	/// Internal graceful shutdown sent by the last external handle.
	Shutdown,
}

/// What one admitted `Operations` entry produced.
#[derive(Clone, Debug, PartialEq, Eq)]
enum Task_Result {
	Planned(Plan),

	Copied(File_Record),

	Embedded(super::Embedded_Assets::Summary),
}

/// One in-flight operation's owner metadata.
enum Flight_Kind {
	Plan_Only {
		Reply: oneshot::Sender<Result<Plan, Failure>>,
	},

	Job_Plan {
		Job: u64,
	},

	Job_File {
		Job: u64,

		Index: usize,

		Destination: String,

		Source: PathBuf,

		Bytes: u64,
	},

	Job_Embed {
		Job: u64,
	},
}

struct Flight {
	Kind: Flight_Kind,

	Generation: u64,

	Lane: Lane,
}

impl Flight {
	fn Job(&self) -> Option<u64> {
		match self.Kind {
			Flight_Kind::Plan_Only { .. } => None,

			Flight_Kind::Job_Plan { Job }
			| Flight_Kind::Job_File { Job, .. }
			| Flight_Kind::Job_Embed { Job } => Some(Job),
		}
	}
}

/// One admitted materialization job owned by the session.
struct Job {
	ID: u64,

	Generation: u64,

	Base: PathBuf,

	Mode: Mode,

	Target: PathBuf,

	Phase: Phase,

	Pending: VecDeque<(usize, Planned_File)>,

	Files: Vec<File_Record>,

	Total_Files: usize,

	In_Flight_Files: usize,

	Copied: usize,

	Skipped_Unchanged: usize,

	Failed: usize,

	Cancelled: usize,

	Timed_Out: usize,

	Abandoned: usize,

	Bytes_Copied: u64,

	Bytes_Skipped: u64,

	First_Failure: Option<(Record_Kind, String)>,

	Embedded: Option<super::Embedded_Assets::Summary>,

	Skipped: Option<Skip_Reason>,

	Stage_Submitted: bool,

	Cancelling: bool,

	Waiters: Vec<oneshot::Sender<Result<Report, Failure>>>,
}

/// The reply shape of one admission request.
enum Start_Reply {
	Wait(oneshot::Sender<Result<Report, Failure>>),

	Detached(oneshot::Sender<Result<u64, Failure>>),
}

impl Start_Reply {
	fn Refuse(self, Failure: Failure) {
		match self {
			Start_Reply::Wait(Tx) => {
				let _ = Tx.send(Err(Failure));
			},

			Start_Reply::Detached(Tx) => {
				let _ = Tx.send(Err(Failure));
			},
		}
	}
}

type Actor_Slot = Arc<Mutex<Option<ReactorHandle<Command>>>>;

fn Slot_Lock(
	Slot: &Mutex<Option<ReactorHandle<Command>>>,
) -> std::sync::MutexGuard<'_, Option<ReactorHandle<Command>>> {
	Slot.lock().unwrap_or_else(|Each| Each.into_inner())
}

/// Forwards `Operations` completions into the session actor's bounded mailbox.
struct Forward;

impl ProactorTrait for Forward {
	type Completion = Completion<Task_Result, String>;

	type Event = Completion<Task_Result, String>;

	fn completed(
		&mut self,

		Completion: Self::Completion,

		out: &mut Outbox<Self::Event>,
	) {
		out.push(Completion);
	}
}

/// Assemble the immutable report of one job (files in destination order).
fn Report_Of(Job: &Job) -> Report {
	let mut Files = Job.Files.clone();

	Files.sort_by(|Left, Right| Left.Destination.cmp(&Right.Destination));

	Report {
		Base: Job.Base.clone(),

		Mode: Job.Mode,

		Skipped: Job.Skipped,

		Files,

		Copied: Job.Copied,

		Skipped_Unchanged: Job.Skipped_Unchanged,

		Failed: Job.Failed,

		Cancelled: Job.Cancelled,

		Timed_Out: Job.Timed_Out,

		Abandoned: Job.Abandoned,

		Bytes_Copied: Job.Bytes_Copied,

		Bytes_Skipped: Job.Bytes_Skipped,

		Embedded: Job.Embedded,
	}
}

/// Fold one settled file operation into a per-file record.
fn File_Record_From(
	Index: usize,

	Destination: String,

	Source: PathBuf,

	Bytes: u64,

	Outcome: Operation_Outcome<Task_Result, String>,

	Timeout: Duration,
) -> File_Record {
	let (Kind, Actual_Bytes, Message) = match Outcome {
		Operation_Outcome::Completed(Task_Result::Copied(Record)) => {
			(Record.Outcome, Record.Bytes, Record.Message)
		},

		Operation_Outcome::Completed(_) => {
			(
				File_Outcome_Kind::Failed,
				Bytes,
				Some(String::from("asset copy returned an unexpected result")),
			)
		},

		Operation_Outcome::Failed(Why) | Operation_Outcome::Degraded(Why) => {
			(File_Outcome_Kind::Failed, Bytes, Some(Why))
		},

		Operation_Outcome::Cancelled => {
			(
				File_Outcome_Kind::Cancelled,
				Bytes,
				Some(String::from("asset copy was cancelled")),
			)
		},

		Operation_Outcome::TimedOut => {
			(
				File_Outcome_Kind::Timed_Out,
				Bytes,
				Some(format!("asset copy exceeded the {Timeout:?} deadline")),
			)
		},
	};

	File_Record {
		Index,

		Destination,

		Source,

		Outcome: Kind,

		Bytes: Actual_Bytes,

		Message,
	}
}

/// The single owner of asset materialization session state.
struct Owner {
	Options: Options,

	Operations: Option<Operations<Task_Result, String>>,

	Forward_Task: Option<tokio::task::JoinHandle<()>>,

	Actor_Slot: Actor_Slot,

	View: Latest<Arc<Snapshot>>,

	Flights: BBTreeMap<RequestKey, Flight>,

	Jobs: BBTreeMap<u64, Job>,

	/// Round-robin queue of live jobs that still have pending file copies.
	Job_Order: VecDeque<u64>,

	Next_Job: u64,

	Generation: u64,

	Ledger: Ring<Record>,

	Job_Ledger: Ring<Job_Record>,

	Counters: Counters,

	Closed: bool,
}

impl Owner {
	/// Publish a fresh immutable view after every state transition.
	fn Publish(&self) {
		let mut Progress: Vec<Job_View> = self
			.Jobs
			.values()
			.map(|Job| {
				Job_View {
					Job: Job.ID,

					Base: Job.Base.clone(),

					Mode: Job.Mode,

					Generation: Job.Generation,

					Phase: Job.Phase,

					Total_Files: Job.Total_Files,

					Settled_Files: Job.Files.len(),

					Pending_Files: Job.Pending.len(),

					In_Flight_Files: Job.In_Flight_Files,

					Copied: Job.Copied,

					Skipped_Unchanged: Job.Skipped_Unchanged,

					Failed: Job.Failed,

					Bytes_Copied: Job.Bytes_Copied,

					Waiters: Job.Waiters.len(),
				}
			})
			.collect();

		Progress.sort_by_key(|Each| Each.Job);

		let Copy_In_Flight = self
			.Flights
			.values()
			.filter(|Each| Each.Lane == Lane::Copy)
			.count();

		let Stage_In_Flight = self
			.Flights
			.values()
			.filter(|Each| Each.Lane == Lane::Stage)
			.count();

		let Pending_Files: usize =
			self.Jobs.values().map(|Job| Job.Pending.len()).sum();

		let Snapshot = Snapshot {
			Generation: self.Generation,

			Closed: self.Closed,

			Jobs_In_Flight: self.Jobs.len(),

			Files_In_Flight: Copy_In_Flight,

			Copy_In_Flight,

			Stage_In_Flight,

			Pending_Files,

			Progress,

			Counters: self.Counters,

			Ledger: self.Ledger.iter().cloned().collect(),

			Ledger_Dropped: self.Ledger.dropped(),

			Job_Ledger: self.Job_Ledger.iter().cloned().collect(),

			Job_Ledger_Dropped: self.Job_Ledger.dropped(),

			Runtime: self.Operations.as_ref().map(|Each| Each.metrics()),
		};

		self.View.publish(Arc::new(Snapshot));
	}

	/// Append one row to the bounded per-file outcome ledger.
	fn Record_File(&mut self, Record: Record) {
		let _ = self.Ledger.push(Record);
	}

	/// Append one row to the bounded job outcome ledger.
	fn Record_Job(&mut self, Record: Job_Record) {
		let _ = self.Job_Ledger.push(Record);
	}

	/// Record a completion that no live flight (or no live generation) owns.
	fn Stale(&mut self, Op: RequestKey, out: &mut Outbox<Event>) {
		self.Counters.Stale += 1;

		self.Record_File(Record {
			Job: 0,

			Generation: self.Generation,

			Op,

			Destination: String::new(),

			Source: PathBuf::new(),

			Outcome: File_Outcome_Kind::Stale,

			Bytes: 0,

			Message: Some(String::from(
				"completion for a stale or unknown operation",
			)),
		});

		out.push(Event::Stale { Op });

		self.Publish();
	}

	/// Remove one live job, reply to its waiters and record its outcome.
	fn Finalize_Job(&mut self, Job_ID: u64, out: &mut Outbox<Event>) {
		let Some(Job) = self.Jobs.remove(&Job_ID) else {
			return;
		};

		self.Job_Order.retain(|Each| *Each != Job_ID);

		let Job_Report = Report_Of(&Job);

		let (Outcome, Reply): (Record_Kind, Result<Report, Failure>) =
			match &Job.First_Failure {
				Some((Kind, Message)) => {
					let Kind = *Kind;

					(
						Kind,
						Err(Failure {
							Kind,

							Message: Message.clone(),

							Report: Job_Report.clone(),
						}),
					)
				},

				None => (Record_Kind::Completed, Ok(Job_Report.clone())),
			};

		match Outcome {
			Record_Kind::Completed => self.Counters.Jobs_Completed += 1,

			Record_Kind::Failed => self.Counters.Jobs_Failed += 1,

			Record_Kind::Cancelled => self.Counters.Jobs_Cancelled += 1,

			Record_Kind::Timed_Out => self.Counters.Jobs_Timed_Out += 1,

			Record_Kind::Invalidated => self.Counters.Jobs_Invalidated += 1,

			Record_Kind::Stale | Record_Kind::Rejected => {},
		}

		let Message = match &Reply {
			Ok(_) => None,

			Err(Failure) => Some(Failure.Message.clone()),
		};

		self.Record_Job(Job_Record {
			Job: Job.ID,

			Base: Job.Base.clone(),

			Mode: Job.Mode,

			Generation: Job.Generation,

			Outcome,

			Files: Job.Total_Files,

			Copied: Job.Copied,

			Skipped_Unchanged: Job.Skipped_Unchanged,

			Failed: Job.Failed,

			Bytes_Copied: Job.Bytes_Copied,

			Message: Message.clone(),
		});

		out.push(Event::Settled {
			Job: Job.ID,

			Base: Job.Base.clone(),

			Mode: Job.Mode,

			Outcome,

			Copied: Job.Copied,

			Skipped_Unchanged: Job.Skipped_Unchanged,

			Failed: Job.Failed,

			Bytes_Copied: Job.Bytes_Copied,

			Message,
		});

		for Waiter in Job.Waiters {
			let _ = Waiter.send(Reply.clone());
		}

		self.Publish();
	}

	/// Stop a job from dispatching more files and settle it once no copy is
	/// still in flight. The first failure recorded wins.
	fn Abort_Job(
		&mut self,

		Job_ID: u64,

		Kind: Record_Kind,

		Message: String,

		out: &mut Outbox<Event>,
	) {
		let (Pending, Remaining) = match self.Jobs.get_mut(&Job_ID) {
			Some(Job) => {
				if Job.First_Failure.is_none() {
					Job.First_Failure = Some((Kind, Message));
				}

				let Pending = Job.Pending.len();

				Job.Pending.clear();

				Job.Abandoned += Pending;

				(Pending, Job.In_Flight_Files)
			},

			None => return,
		};

		self.Counters.Files_Abandoned += Pending as u64;

		self.Job_Order.retain(|Each| *Each != Job_ID);

		if Remaining == 0 {
			self.Finalize_Job(Job_ID, out);
		}
	}

	/// Move a job whose files all settled on to the embed stage or to
	/// settlement.
	fn Finish_Files(&mut self, Job_ID: u64, out: &mut Outbox<Event>) {
		let (Job_Mode, Has_Failure, In_Flight, Pending) =
			match self.Jobs.get(&Job_ID) {
				Some(Job) => {
					(
						Job.Mode,
						Job.First_Failure.is_some(),
						Job.In_Flight_Files,
						Job.Pending.len(),
					)
				},

				None => return,
			};

		if In_Flight > 0 || Pending > 0 {
			return;
		}

		if Has_Failure {
			self.Finalize_Job(Job_ID, out);

			return;
		}

		if Job_Mode == Mode::Materialize {
			if let Some(Job) = self.Jobs.get_mut(&Job_ID) {
				if !Job.Stage_Submitted {
					Job.Phase = Phase::Embedding;
				}
			}
		} else {
			self.Finalize_Job(Job_ID, out);
		}
	}

	/// Fill the copy lane from the round-robin job queue.
	fn Dispatch_Copy(&mut self, out: &mut Outbox<Event>) {
		loop {
			if self.Closed {
				break;
			}

			if self
				.Flights
				.values()
				.filter(|Each| Each.Lane == Lane::Copy)
				.count()
				>= self.Options.Copy_Workers
			{
				break;
			}

			let Some(Job_ID) = self.Job_Order.pop_front() else {
				break;
			};

			let Next = match self.Jobs.get_mut(&Job_ID) {
				Some(Job) => {
					if Job.First_Failure.is_some()
						|| Job.Phase != Phase::Copying
					{
						None
					} else {
						Job.Pending.pop_front().map(|(Index, File)| {
							(Index, File, Job.Target.clone(), Job.Generation)
						})
					}
				},

				None => None,
			};

			let Some((Index, File, Target, Generation)) = Next else {
				continue;
			};

			if self.Jobs.get(&Job_ID).is_some_and(|Job| !Job.Pending.is_empty())
			{
				self.Job_Order.push_back(Job_ID);
			}

			let Some(Operations) = self.Operations.clone() else {
				if let Some(Job) = self.Jobs.get_mut(&Job_ID) {
					Job.Pending.push_front((Index, File));
				}

				self.Abort_Job(
					Job_ID,
					Record_Kind::Failed,
					String::from("asset proactor is shut down"),
					out,
				);

				break;
			};

			let Destination = File.Destination.clone();

			let Source = File.Source.clone();

			let Bytes = File.Bytes;

			let Task_Source = Source.clone();

			let Task_Destination = Destination.clone();

			let Task_Target = Target.clone();

			let Future = async move {
				Hosted::Execution::Spawn::Blocking(
					Hosted::Execution::Lane::ExecutionLane::Background,
					move || -> Result<Task_Result, String> {
						match super::Asset_Plan::Copy_File(
							&Task_Source,
							&Task_Target.join(&Task_Destination),
							&Task_Target,
						) {
							Ok(Copy_Outcome::Copied { Bytes }) => {
								Ok(Task_Result::Copied(File_Record {
									Index: 0,

									Destination: Task_Destination,

									Source: Task_Source,

									Outcome: File_Outcome_Kind::Copied,

									Bytes,

									Message: None,
								}))
							},

							Ok(Copy_Outcome::Skipped { Bytes }) => {
								Ok(Task_Result::Copied(File_Record {
									Index: 0,

									Destination: Task_Destination,

									Source: Task_Source,

									Outcome:
										File_Outcome_Kind::Skipped_Unchanged,

									Bytes,

									Message: None,
								}))
							},

							Err(Error) => {
								Err(format!(
									"copy {} -> {}: {Error}",
									Task_Source.display(),
									Task_Destination
								))
							},
						}
					},
				)
				.await
				.await
				.map_err(|Why| format!("asset copy worker failed: {Why}"))?
			};

			match Operations.try_submit_timeout(Future, self.Options.Timeout) {
				Ok(Handle) => {
					let Op = Handle.key();

					Handle.detach();

					self.Flights.insert(
						Op,
						Flight {
							Kind: Flight_Kind::Job_File {
								Job: Job_ID,
								Index,
								Destination: Destination.clone(),
								Source: Source.clone(),
								Bytes,
							},

							Generation,

							Lane: Lane::Copy,
						},
					);

					self.Counters.Files_Submitted += 1;

					if let Some(Job) = self.Jobs.get_mut(&Job_ID) {
						Job.In_Flight_Files += 1;
					}

					self.Publish();
				},

				Err(_) => {
					if let Some(Job) = self.Jobs.get_mut(&Job_ID) {
						Job.Pending.push_front((Index, File));
					}

					self.Counters.Rejected += 1;

					self.Abort_Job(
						Job_ID,
						Record_Kind::Failed,
						String::from("asset proactor is at capacity"),
						out,
					);

					break;
				},
			}
		}
	}

	/// Fill the stage lane with jobs awaiting the embed stage.
	fn Dispatch_Stage(&mut self, out: &mut Outbox<Event>) {
		loop {
			if self.Closed {
				break;
			}

			let Stage_In_Flight = self
				.Flights
				.values()
				.filter(|Each| Each.Lane == Lane::Stage)
				.count();

			if Stage_In_Flight >= self.Options.Stage_Workers {
				break;
			}

			let mut Next: Option<(u64, PathBuf, u64)> = None;

			for (Job_ID, Job) in &self.Jobs {
				if Job.Phase != Phase::Embedding
					|| Job.Stage_Submitted
					|| Job.First_Failure.is_some()
					|| Job.Cancelling
				{
					continue;
				}

				if Next.as_ref().map_or(true, |(ID, ..)| *Job_ID < *ID) {
					Next = Some((*Job_ID, Job.Base.clone(), Job.Generation));
				}
			}

			let Some((Job_ID, Base, Generation)) = Next else {
				break;
			};

			let Some(Operations) = self.Operations.clone() else {
				self.Abort_Job(
					Job_ID,
					Record_Kind::Failed,
					String::from("asset proactor is shut down"),
					out,
				);

				break;
			};

			let Future = async move {
				Hosted::Execution::Spawn::Blocking(
					Hosted::Execution::Lane::ExecutionLane::Background,
					move || -> Result<Task_Result, String> {
						match super::Embedded_Assets::Run(&Base) {
							Ok(Summary) => Ok(Task_Result::Embedded(Summary)),

							Err(Why) => Err(format!("embedded assets: {Why}")),
						}
					},
				)
				.await
				.await
				.map_err(|Why| format!("asset stage worker failed: {Why}"))?
			};

			match Operations.try_submit_timeout(Future, self.Options.Timeout) {
				Ok(Handle) => {
					let Op = Handle.key();

					Handle.detach();

					self.Flights.insert(
						Op,
						Flight {
							Kind: Flight_Kind::Job_Embed { Job: Job_ID },

							Generation,

							Lane: Lane::Stage,
						},
					);

					if let Some(Job) = self.Jobs.get_mut(&Job_ID) {
						Job.Stage_Submitted = true;
					}

					self.Counters.Stages_Submitted += 1;

					out.push(Event::Stage_Started {
						Job: Job_ID,

						Op,

						Embed: true,
					});

					self.Publish();
				},

				Err(_) => {
					self.Counters.Rejected += 1;

					self.Abort_Job(
						Job_ID,
						Record_Kind::Failed,
						String::from("asset proactor is at capacity"),
						out,
					);

					break;
				},
			}
		}
	}

	/// Dispatch pending copy and stage work; never blocks.
	fn Dispatch(&mut self, out: &mut Outbox<Event>) {
		if self.Closed {
			return;
		}

		self.Dispatch_Copy(out);

		self.Dispatch_Stage(out);
	}

	/// Handle `Command::Plan`: one stage-lane operation computing the pure
	/// plan.
	fn Plan_Command(
		&mut self,

		Base: PathBuf,

		Reply: oneshot::Sender<Result<Plan, Failure>>,

		out: &mut Outbox<Event>,
	) {
		if self.Closed {
			let _ = Reply.send(Err(Failure::Refused(
				Record_Kind::Rejected,
				String::from("asset proactor is shut down"),
			)));

			return;
		}

		let Stage_In_Flight = self
			.Flights
			.values()
			.filter(|Each| Each.Lane == Lane::Stage)
			.count();

		if Stage_In_Flight >= self.Options.Stage_Workers {
			self.Counters.Rejected += 1;

			out.push(Event::Rejected { Base: Base.clone(), Mode: Mode::Copy });

			self.Publish();

			let _ = Reply.send(Err(Failure::Refused(
				Record_Kind::Rejected,
				format!(
					"asset proactor lane {} is at capacity ({} in flight); \
					 retry later",
					Lane::Stage.As_Str(),
					self.Options.Stage_Workers
				),
			)));

			return;
		}

		let Some(Operations) = self.Operations.clone() else {
			self.Counters.Rejected += 1;

			out.push(Event::Rejected { Base: Base.clone(), Mode: Mode::Copy });

			self.Publish();

			let _ = Reply.send(Err(Failure::Refused(
				Record_Kind::Rejected,
				String::from("asset proactor is shut down"),
			)));

			return;
		};

		let Task_Base = Base.clone();

		let Future = async move {
			Hosted::Execution::Spawn::Blocking(
				Hosted::Execution::Lane::ExecutionLane::Background,
				move || -> Result<Task_Result, String> {
					Plan::Of(&Task_Base).map(Task_Result::Planned)
				},
			)
			.await
			.await
			.map_err(|Why| format!("asset plan worker failed: {Why}"))?
		};

		let Generation = self.Generation;

		match Operations.try_submit_timeout(Future, self.Options.Timeout) {
			Ok(Handle) => {
				let Op = Handle.key();

				Handle.detach();

				self.Flights.insert(
					Op,
					Flight {
						Kind: Flight_Kind::Plan_Only { Reply },

						Generation,

						Lane: Lane::Stage,
					},
				);

				self.Counters.Stages_Submitted += 1;

				self.Publish();
			},

			Err(_) => {
				self.Counters.Rejected += 1;

				out.push(Event::Rejected { Base, Mode: Mode::Copy });

				self.Publish();

				let _ = Reply.send(Err(Failure::Refused(
					Record_Kind::Rejected,
					String::from("asset proactor is at capacity; retry later"),
				)));
			},
		}
	}

	/// Admit one job (or join the live job with the same key), or refuse it
	/// explicitly when a bound is reached.
	fn Admit(
		&mut self,

		Base: PathBuf,

		Mode: Mode,

		Reply: Start_Reply,

		out: &mut Outbox<Event>,
	) {
		if self.Closed {
			Reply.Refuse(Failure::Refused(
				Record_Kind::Rejected,
				String::from("asset proactor is shut down"),
			));

			return;
		}

		if let Some(Job) = self.Jobs.values_mut().find(|Each| {
			Each.Base == Base
				&& Each.Mode == Mode
				&& !Each.Cancelling
				&& Each.First_Failure.is_none()
		}) {
			let Job_ID = Job.ID;

			self.Counters.Coalesced += 1;

			out.push(Event::Coalesced {
				Job: Job_ID,
				Base: Base.clone(),
				Mode,
			});

			match Reply {
				Start_Reply::Wait(Tx) => {
					Job.Waiters.push(Tx);
				},

				Start_Reply::Detached(Tx) => {
					let _ = Tx.send(Ok(Job_ID));
				},
			}

			self.Publish();

			return;
		}

		if self.Jobs.len() >= self.Options.Max_Jobs {
			self.Counters.Rejected += 1;

			out.push(Event::Rejected { Base: Base.clone(), Mode });

			self.Publish();

			Reply.Refuse(Failure::Refused(
				Record_Kind::Rejected,
				format!(
					"asset proactor is at capacity ({} jobs in flight); retry \
					 later",
					self.Options.Max_Jobs
				),
			));

			return;
		}

		let Stage_In_Flight = self
			.Flights
			.values()
			.filter(|Each| Each.Lane == Lane::Stage)
			.count();

		if Stage_In_Flight >= self.Options.Stage_Workers {
			self.Counters.Rejected += 1;

			out.push(Event::Rejected { Base: Base.clone(), Mode });

			self.Publish();

			Reply.Refuse(Failure::Refused(
				Record_Kind::Rejected,
				format!(
					"asset proactor lane {} is at capacity ({} in flight); \
					 retry later",
					Lane::Stage.As_Str(),
					self.Options.Stage_Workers
				),
			));

			return;
		}

		let Some(Operations) = self.Operations.clone() else {
			self.Counters.Rejected += 1;

			out.push(Event::Rejected { Base, Mode });

			self.Publish();

			Reply.Refuse(Failure::Refused(
				Record_Kind::Rejected,
				String::from("asset proactor is shut down"),
			));

			return;
		};

		let Task_Base = Base.clone();

		let Future = async move {
			Hosted::Execution::Spawn::Blocking(
				Hosted::Execution::Lane::ExecutionLane::Background,
				move || -> Result<Task_Result, String> {
					Plan::Of(&Task_Base).map(Task_Result::Planned)
				},
			)
			.await
			.await
			.map_err(|Why| format!("asset plan worker failed: {Why}"))?
		};

		let Generation = self.Generation;

		match Operations.try_submit_timeout(Future, self.Options.Timeout) {
			Ok(Handle) => {
				let Op = Handle.key();

				Handle.detach();

				let Job_ID = self.Next_Job;

				self.Next_Job += 1;

				let (Waiters, Detached) = match Reply {
					Start_Reply::Wait(Tx) => (vec![Tx], None),

					Start_Reply::Detached(Tx) => (Vec::new(), Some(Tx)),
				};

				self.Jobs.insert(
					Job_ID,
					Job {
						ID: Job_ID,

						Generation,

						Base: Base.clone(),

						Mode,

						Target: PathBuf::new(),

						Phase: Phase::Planning,

						Pending: VecDeque::new(),

						Files: Vec::new(),

						Total_Files: 0,

						In_Flight_Files: 0,

						Copied: 0,

						Skipped_Unchanged: 0,

						Failed: 0,

						Cancelled: 0,

						Timed_Out: 0,

						Abandoned: 0,

						Bytes_Copied: 0,

						Bytes_Skipped: 0,

						First_Failure: None,

						Embedded: None,

						Skipped: None,

						Stage_Submitted: false,

						Cancelling: false,

						Waiters,
					},
				);

				self.Flights.insert(
					Op,
					Flight {
						Kind: Flight_Kind::Job_Plan { Job: Job_ID },

						Generation,

						Lane: Lane::Stage,
					},
				);

				self.Counters.Jobs_Submitted += 1;

				self.Counters.Stages_Submitted += 1;

				if let Some(Tx) = Detached {
					let _ = Tx.send(Ok(Job_ID));
				}

				self.Publish();
			},

			Err(_) => {
				self.Counters.Rejected += 1;

				out.push(Event::Rejected { Base, Mode });

				self.Publish();

				Reply.Refuse(Failure::Refused(
					Record_Kind::Rejected,
					String::from("asset proactor is at capacity; retry later"),
				));
			},
		}
	}

	/// Cancel one live job: stop dispatching, abandon pending files and ask
	/// `Operations` to cancel every in-flight entry of the job.
	fn Cancel_Job(
		&mut self,

		Job_ID: u64,

		Reply: oneshot::Sender<bool>,

		out: &mut Outbox<Event>,
	) {
		let Some(Job) = self.Jobs.get_mut(&Job_ID) else {
			let _ = Reply.send(false);

			return;
		};

		if Job.Cancelling {
			let _ = Reply.send(false);

			return;
		}

		Job.Cancelling = true;

		if Job.First_Failure.is_none() {
			Job.First_Failure = Some((
				Record_Kind::Cancelled,
				String::from("asset job was cancelled"),
			));
		}

		let Pending = Job.Pending.len();

		Job.Pending.clear();

		Job.Abandoned += Pending;

		self.Counters.Files_Abandoned += Pending as u64;

		self.Job_Order.retain(|Each| *Each != Job_ID);

		let Keys: Vec<RequestKey> = self
			.Flights
			.iter()
			.filter(|(_, Flight)| Flight.Job() == Some(Job_ID))
			.map(|(Key, _)| *Key)
			.collect();

		if Keys.is_empty() {
			// Nothing is in flight for this job; settle it now.
			self.Finalize_Job(Job_ID, out);

			let _ = Reply.send(true);

			return;
		}

		self.Publish();

		if Hosted::Execution::Runtime::Available() {
			if let Some(Operations) = self.Operations.clone() {
				let _ = Hosted::Execution::Spawn::Owned(
					Hosted::Execution::Lane::ExecutionLane::Background,
					async move {
						for Key in Keys {
							let _ = Operations.cancel(Key).await;
						}

						let _ = Reply.send(true);
					},
				);
			} else {
				let _ = Reply.send(false);
			}
		} else {
			let _ = Reply.send(false);
		}
	}

	/// Supersede every live job and in-flight operation: reply to waiters,
	/// record job rows and ask `Operations` to cancel the drained entries.
	fn Supersede(
		&mut self,

		Reason: &str,

		Kind: Record_Kind,

		out: &mut Outbox<Event>,
	) -> usize {
		let Jobs: Vec<Job> = std::mem::take(&mut self.Jobs)
			.into_iter()
			.map(|(_, Job)| Job)
			.collect();

		self.Job_Order.clear();

		let Count = Jobs.len();

		for Job in Jobs {
			let Pending = Job.Pending.len();

			self.Counters.Files_Abandoned += Pending as u64;

			self.Counters.Jobs_Invalidated += 1;

			let mut Job_Report = Report_Of(&Job);

			Job_Report.Abandoned += Pending;

			let Failure = Failure {
				Kind,

				Message: Reason.to_string(),

				Report: Job_Report.clone(),
			};

			self.Record_Job(Job_Record {
				Job: Job.ID,

				Base: Job.Base.clone(),

				Mode: Job.Mode,

				Generation: Job.Generation,

				Outcome: Kind,

				Files: Job.Total_Files,

				Copied: Job.Copied,

				Skipped_Unchanged: Job.Skipped_Unchanged,

				Failed: Job.Failed,

				Bytes_Copied: Job.Bytes_Copied,

				Message: Some(Reason.to_string()),
			});

			out.push(Event::Settled {
				Job: Job.ID,

				Base: Job.Base.clone(),

				Mode: Job.Mode,

				Outcome: Kind,

				Copied: Job.Copied,

				Skipped_Unchanged: Job.Skipped_Unchanged,

				Failed: Job.Failed,

				Bytes_Copied: Job.Bytes_Copied,

				Message: Some(Reason.to_string()),
			});

			for Waiter in Job.Waiters {
				let _ = Waiter.send(Err(Failure.clone()));
			}
		}

		let Flights: Vec<(RequestKey, Flight)> =
			std::mem::take(&mut self.Flights).into_iter().collect();

		for (Key, Flight) in Flights {
			match Flight.Kind {
				Flight_Kind::Plan_Only { Reply } => {
					let _ = Reply
						.send(Err(Failure::Refused(Kind, Reason.to_string())));

					self.Counters.Stages_Failed += 1;
				},

				Flight_Kind::Job_File { .. } => {
					self.Counters.Files_Invalidated += 1;
				},

				Flight_Kind::Job_Plan { .. }
				| Flight_Kind::Job_Embed { .. } => {
					self.Counters.Stages_Failed += 1;
				},
			}

			if let Some(Operations) = self.Operations.clone() {
				let _ = Hosted::Execution::Spawn::Owned(
					Hosted::Execution::Lane::ExecutionLane::Background,
					async move {
						let _ = Operations.cancel(Key).await;
					},
				);
			}
		}

		Count
	}

	/// React to one settled `Operations` entry.
	fn On_Completed(
		&mut self,

		Op: RequestKey,

		Outcome: Operation_Outcome<Task_Result, String>,

		out: &mut Outbox<Event>,
	) {
		let Some(Flight) = self.Flights.remove(&Op) else {
			self.Stale(Op, out);

			return;
		};

		if Flight.Generation != self.Generation {
			self.Stale(Op, out);

			return;
		}

		match Flight.Kind {
			Flight_Kind::Plan_Only { Reply } => {
				match Outcome {
					Operation_Outcome::Completed(Task_Result::Planned(
						Plan,
					)) => {
						self.Counters.Stages_Completed += 1;

						let _ = Reply.send(Ok(Plan));
					},

					Operation_Outcome::Completed(_) => {
						self.Counters.Stages_Failed += 1;

						let _ = Reply.send(Err(Failure::Refused(
							Record_Kind::Failed,
							String::from(
								"asset plan returned an unexpected result",
							),
						)));
					},

					Operation_Outcome::Failed(Message)
					| Operation_Outcome::Degraded(Message) => {
						self.Counters.Stages_Failed += 1;

						let _ = Reply.send(Err(Failure::Refused(
							Record_Kind::Failed,
							Message,
						)));
					},

					Operation_Outcome::Cancelled => {
						self.Counters.Stages_Failed += 1;

						let _ = Reply.send(Err(Failure::Refused(
							Record_Kind::Cancelled,
							String::from("asset plan was cancelled"),
						)));
					},

					Operation_Outcome::TimedOut => {
						self.Counters.Stages_Failed += 1;

						let _ = Reply.send(Err(Failure::Refused(
							Record_Kind::Timed_Out,
							format!(
								"asset plan exceeded the {:?} deadline",
								self.Options.Timeout
							),
						)));
					},
				}

				self.Publish();
			},

			Flight_Kind::Job_Plan { Job } => {
				self.On_Plan_Settled(Job, Op, Outcome, out);
			},

			Flight_Kind::Job_File {
				Job,

				Index,

				Destination,

				Source,

				Bytes,
			} => {
				self.On_File_Settled(
					Job,
					Op,
					Index,
					Destination,
					Source,
					Bytes,
					Outcome,
					out,
				);
			},

			Flight_Kind::Job_Embed { Job } => {
				self.On_Embed_Settled(Job, Outcome, out);
			},
		}

		self.Dispatch(out);
	}

	/// Fold one settled plan operation into its job.
	fn On_Plan_Settled(
		&mut self,

		Job_ID: u64,

		Op: RequestKey,

		Outcome: Operation_Outcome<Task_Result, String>,

		out: &mut Outbox<Event>,
	) {
		if !self.Jobs.contains_key(&Job_ID) {
			self.Stale(Op, out);

			return;
		}

		let Some(Job) = self.Jobs.get(&Job_ID) else {
			return;
		};

		if Job.Cancelling || Job.First_Failure.is_some() {
			// The job was cancelled or failed while its plan was in flight:
			// discard the plan and settle once no copy remains in flight.
			let (Kind, Message) = Job.First_Failure.clone().unwrap_or((
				Record_Kind::Cancelled,
				String::from("asset job was cancelled"),
			));

			if matches!(Outcome, Operation_Outcome::Completed(_)) {
				self.Counters.Stages_Completed += 1;
			} else {
				self.Counters.Stages_Failed += 1;
			}

			self.Abort_Job(Job_ID, Kind, Message, out);

			return;
		}

		match Outcome {
			Operation_Outcome::Completed(Task_Result::Planned(
				Plan::Skipped(Reason),
			)) => {
				self.Counters.Stages_Completed += 1;

				if let Some(Job) = self.Jobs.get_mut(&Job_ID) {
					Job.Skipped = Some(Reason);

					Job.Phase = Phase::Settled;
				}

				self.Finalize_Job(Job_ID, out);
			},

			Operation_Outcome::Completed(Task_Result::Planned(
				Plan::Ready(Ready),
			)) => {
				self.Counters.Stages_Completed += 1;

				if Ready.Files.len() > self.Options.Max_Files {
					self.Abort_Job(
						Job_ID,
						Record_Kind::Failed,
						format!(
							"asset plan has {} files, above the {} file bound",
							Ready.Files.len(),
							self.Options.Max_Files
						),
						out,
					);

					return;
				}

				let Total = Ready.Files.len();

				let Bytes = Ready.Total_Bytes;

				if let Some(Job) = self.Jobs.get_mut(&Job_ID) {
					Job.Target = Ready.Target;

					Job.Total_Files = Total;

					Job.Pending = Ready.Files.into_iter().enumerate().collect();

					Job.Phase = Phase::Copying;
				}

				self.Counters.Files_Planned += Total as u64;

				let Some((Base, Mode)) = self
					.Jobs
					.get(&Job_ID)
					.map(|Job| (Job.Base.clone(), Job.Mode))
				else {
					return;
				};

				out.push(Event::Planned {
					Job: Job_ID,
					Op,
					Files: Total,
					Bytes,
				});

				out.push(Event::Started {
					Job: Job_ID,

					Base,

					Mode,

					Files: Total,
				});

				self.Publish();

				if Total == 0 {
					self.Finish_Files(Job_ID, out);
				} else {
					self.Job_Order.push_back(Job_ID);
				}
			},

			Operation_Outcome::Completed(_) => {
				self.Counters.Stages_Failed += 1;

				self.Abort_Job(
					Job_ID,
					Record_Kind::Failed,
					String::from("asset plan returned an unexpected result"),
					out,
				);
			},

			Operation_Outcome::Failed(Message)
			| Operation_Outcome::Degraded(Message) => {
				self.Counters.Stages_Failed += 1;

				self.Abort_Job(Job_ID, Record_Kind::Failed, Message, out);
			},

			Operation_Outcome::Cancelled => {
				self.Counters.Stages_Failed += 1;

				self.Abort_Job(
					Job_ID,
					Record_Kind::Cancelled,
					String::from("asset plan was cancelled"),
					out,
				);
			},

			Operation_Outcome::TimedOut => {
				self.Counters.Stages_Failed += 1;

				self.Abort_Job(
					Job_ID,
					Record_Kind::Timed_Out,
					format!(
						"asset plan exceeded the {:?} deadline",
						self.Options.Timeout
					),
					out,
				);
			},
		}
	}

	/// Fold one settled file copy into its job and the ledgers.
	fn On_File_Settled(
		&mut self,

		Job_ID: u64,

		Op: RequestKey,

		Index: usize,

		Destination: String,

		Source: PathBuf,

		Bytes: u64,

		Outcome: Operation_Outcome<Task_Result, String>,

		out: &mut Outbox<Event>,
	) {
		let Record = File_Record_From(
			Index,
			Destination.clone(),
			Source.clone(),
			Bytes,
			Outcome,
			self.Options.Timeout,
		);

		match Record.Outcome {
			File_Outcome_Kind::Copied => {
				self.Counters.Files_Copied += 1;

				self.Counters.Bytes_Copied += Record.Bytes;
			},

			File_Outcome_Kind::Skipped_Unchanged => {
				self.Counters.Files_Skipped += 1;

				self.Counters.Bytes_Skipped += Record.Bytes;
			},

			File_Outcome_Kind::Failed => {
				self.Counters.Files_Failed += 1;
			},

			File_Outcome_Kind::Cancelled => {
				self.Counters.Files_Cancelled += 1;
			},

			File_Outcome_Kind::Timed_Out => {
				self.Counters.Files_Timed_Out += 1;
			},

			_ => {},
		}

		self.Record_File(Record {
			Job: Job_ID,

			Generation: self.Generation,

			Op,

			Destination: Destination.clone(),

			Source: Source.clone(),

			Outcome: Record.Outcome,

			Bytes: Record.Bytes,

			Message: Record.Message.clone(),
		});

		out.push(Event::File_Settled {
			Job: Job_ID,

			Destination,

			Outcome: Record.Outcome,

			Bytes: Record.Bytes,
		});

		if !self.Jobs.contains_key(&Job_ID) {
			// The job was superseded while the copy settled; the completion
			// is recorded as stale rather than applied to a newer job.
			self.Stale(Op, out);

			return;
		}

		let Some(Job) = self.Jobs.get_mut(&Job_ID) else {
			return;
		};

		Job.In_Flight_Files = Job.In_Flight_Files.saturating_sub(1);

		match Record.Outcome {
			File_Outcome_Kind::Copied => {
				Job.Copied += 1;

				Job.Bytes_Copied += Record.Bytes;
			},

			File_Outcome_Kind::Skipped_Unchanged => {
				Job.Skipped_Unchanged += 1;

				Job.Bytes_Skipped += Record.Bytes;
			},

			File_Outcome_Kind::Failed => {
				Job.Failed += 1;

				if Job.First_Failure.is_none() {
					Job.First_Failure = Some((
						Record_Kind::Failed,
						Record.Message.clone().unwrap_or_else(|| {
							String::from("asset copy failed")
						}),
					));
				}
			},

			File_Outcome_Kind::Cancelled => {
				Job.Cancelled += 1;
			},

			File_Outcome_Kind::Timed_Out => {
				Job.Timed_Out += 1;

				if Job.First_Failure.is_none() {
					Job.First_Failure = Some((
						Record_Kind::Timed_Out,
						Record.Message.clone().unwrap_or_else(|| {
							String::from("asset copy exceeded its deadline")
						}),
					));
				}
			},

			_ => {},
		}

		Job.Files.push(Record);

		if Job.First_Failure.is_some() {
			// Fail fast: stop dispatching further files for this job, keep
			// the already in-flight copies so their outcomes are recorded.
			let Pending = Job.Pending.len();

			Job.Pending.clear();

			Job.Abandoned += Pending;

			self.Counters.Files_Abandoned += Pending as u64;

			self.Job_Order.retain(|Each| *Each != Job_ID);
		}

		self.Publish();

		self.Finish_Files(Job_ID, out);
	}

	/// Fold one settled embed stage into its job.
	fn On_Embed_Settled(
		&mut self,

		Job_ID: u64,

		Outcome: Operation_Outcome<Task_Result, String>,

		out: &mut Outbox<Event>,
	) {
		if !self.Jobs.contains_key(&Job_ID) {
			return;
		}

		match Outcome {
			Operation_Outcome::Completed(Task_Result::Embedded(Summary)) => {
				self.Counters.Stages_Completed += 1;

				if let Some(Job) = self.Jobs.get_mut(&Job_ID) {
					Job.Embedded = Some(Summary);
				}

				self.Finalize_Job(Job_ID, out);
			},

			Operation_Outcome::Completed(_) => {
				self.Counters.Stages_Failed += 1;

				self.Abort_Job(
					Job_ID,
					Record_Kind::Failed,
					String::from(
						"embedded asset stage returned an unexpected result",
					),
					out,
				);
			},

			Operation_Outcome::Failed(Message)
			| Operation_Outcome::Degraded(Message) => {
				self.Counters.Stages_Failed += 1;

				self.Abort_Job(Job_ID, Record_Kind::Failed, Message, out);
			},

			Operation_Outcome::Cancelled => {
				self.Counters.Stages_Failed += 1;

				self.Abort_Job(
					Job_ID,
					Record_Kind::Cancelled,
					String::from("embedded asset stage was cancelled"),
					out,
				);
			},

			Operation_Outcome::TimedOut => {
				self.Counters.Stages_Failed += 1;

				self.Abort_Job(
					Job_ID,
					Record_Kind::Timed_Out,
					format!(
						"embedded asset stage exceeded the {:?} deadline",
						self.Options.Timeout
					),
					out,
				);
			},
		}
	}
}

impl ReactorTrait for Owner {
	type Command = Command;

	type Event = Event;

	fn handle(&mut self, Message: Command, out: &mut Outbox<Event>) {
		match Message {
			Command::Plan { Base, Reply } => {
				self.Plan_Command(Base, Reply, out);
			},

			Command::Start { Base, Mode, Reply } => {
				self.Admit(Base, Mode, Start_Reply::Wait(Reply), out);
			},

			Command::Submit { Base, Mode, Reply } => {
				self.Admit(Base, Mode, Start_Reply::Detached(Reply), out);
			},

			Command::Cancel { Job, Reply } => {
				self.Cancel_Job(Job, Reply, out);
			},

			Command::Invalidate { Reply } => {
				self.Generation += 1;

				let Superseded = self.Supersede(
					"asset job superseded by invalidation",
					Record_Kind::Invalidated,
					out,
				);

				out.push(Event::Invalidated {
					Generation: self.Generation,

					Superseded_Jobs: Superseded,
				});

				self.Publish();

				let _ = Reply.send(self.Generation);
			},

			Command::Completed(Completion { key: Op, outcome: Outcome }) => {
				self.On_Completed(Op, Outcome, out);
			},

			Command::Shutdown => {
				if self.Closed {
					return;
				}

				self.Closed = true;

				self.Generation += 1;

				let Cancelled = self.Supersede(
					"asset proactor is shutting down",
					Record_Kind::Invalidated,
					out,
				);

				// Drop the runtime handle and the forwarding proactor so the
				// completion mailbox closes and the forward task ends.
				self.Operations.take();

				if let Some(Task) = self.Forward_Task.take() {
					Task.abort();
				}

				// Release the stored self-handle clone; the last external
				// handle already dropped before sending Shutdown.
				let Own = Slot_Lock(&self.Actor_Slot).take();

				drop(Own);

				out.push(Event::Shutdown { Cancelled_Jobs: Cancelled });

				self.Publish();
			},
		}
	}
}

/// Cheap cloneable handle to one running asset materialization session.
#[derive(Clone)]
pub struct Handle {
	Inner: Arc<Handle_Inner>,
}

struct Handle_Inner {
	Actor: ReactorHandle<Command>,

	View: Latest<Arc<Snapshot>>,
}

impl Drop for Handle_Inner {
	fn drop(&mut self) {
		if self.Actor.is_closed() {
			return;
		}

		if Hosted::Execution::Runtime::Available() {
			let Actor = self.Actor.clone();

			let _ = Hosted::Execution::Spawn::Owned(
				Hosted::Execution::Lane::ExecutionLane::Background,
				async move {
					let _ = Actor.send(Command::Shutdown).await;
				},
			);
		} else {
			let _ = self.Actor.try_send(Command::Shutdown);
		}
	}
}

impl Handle {
	/// The newest published session snapshot (lock-free, never awaits).
	pub fn Snapshot(&self) -> Snapshot {
		let View = self.Inner.View.borrow();

		(**View).clone()
	}

	/// Observe every newly published snapshot (progress, counters, ledgers).
	pub fn Subscribe(&self) -> tokio::sync::watch::Receiver<Arc<Snapshot>> {
		self.Inner.View.subscribe()
	}

	/// Whether the session command port refuses new requests.
	pub fn is_closed(&self) -> bool { self.Inner.Actor.is_closed() }

	/// Compute the pure plan for `Base` without writing anything.
	///
	/// # Errors
	///
	/// Returns a typed refusal (capacity, shutdown, timeout, cancelled) or
	/// the plan's path refusal.
	pub async fn Plan(
		&self,

		Base: impl Into<PathBuf>,
	) -> Result<Plan, Failure> {
		let Base = Base.into();

		let (Reply, Response) = oneshot::channel();

		self.Inner.Actor.send(Command::Plan { Base, Reply }).await.map_err(
			|_| {
				Failure::Refused(
					Record_Kind::Rejected,
					String::from("asset proactor is closed"),
				)
			},
		)?;

		Response.await.map_err(|_| {
			Failure::Refused(
				Record_Kind::Stale,
				String::from("asset proactor dropped the request"),
			)
		})?
	}

	/// Run one materialization job in an explicit `Mode` and await its typed
	/// report.
	///
	/// Records one `Maintain.Asset.Proactor` `Hosted::Stage` row with wall, CPU
	/// and peak working set for the Asset workload; telemetry is best-effort
	/// observation and never changes the returned report or failure.
	///
	/// # Errors
	///
	/// Returns a typed `Failure` for copy/embed/plan failures, cancellation,
	/// timeout, stale invalidation or a capacity/shutdown refusal.
	pub async fn Run(
		&self,

		Base: impl Into<PathBuf>,

		Mode: Mode,
	) -> Result<Report, Failure> {
		let Base = Base.into();

		let (Outcome, Measured) = Hosted::Stage::Measure_Async(async {
			let (Reply, Response) = oneshot::channel();

			self.Inner
				.Actor
				.send(Command::Start { Base, Mode, Reply })
				.await
				.map_err(|_| {
				Failure::Refused(
					Record_Kind::Rejected,
					String::from("asset proactor is closed"),
				)
			})?;

			Response.await.map_err(|_| {
				Failure::Refused(
					Record_Kind::Stale,
					String::from("asset proactor dropped the request"),
				)
			})
		})
		.await;

		let Detail = match &Outcome {
			Ok(Report) => {
				Hosted::Stage::Detail::New(
					Hosted::Stage::Cache_Status::Uncached,
					Hosted::Stage::Why_Rebuilt::Always_Run,
				)
				.With_Changed(Report.Copied > 0)
			},

			Err(_) => {
				Hosted::Stage::Detail::New(
					Hosted::Stage::Cache_Status::Uncached,
					Hosted::Stage::Why_Rebuilt::Unknown,
				)
				.With_Success(false)
			},
		};

		let _ = ::Generator::Stage::Record(
			"Maintain.Asset.Proactor",
			"Element/Mountain/Composition/Configuration/Source/Tauri/Asset_Proactor.rs",
			Measured,
			Detail,
		);

		Outcome
	}

	/// Materialize `Base` (copy + embed/prune/validate/manifest), awaiting the
	/// typed report.
	///
	/// # Errors
	///
	/// Returns a typed `Failure` for copy/embed/plan failures, cancellation,
	/// timeout, stale invalidation or a capacity/shutdown refusal.
	pub async fn Materialize(
		&self,

		Base: impl Into<PathBuf>,
	) -> Result<Report, Failure> {
		self.Run(Base, Mode::Materialize).await
	}

	/// Admit a detached job and return its job id immediately for
	/// `Cancel`/`Snapshot` observation.
	///
	/// # Errors
	///
	/// Returns a typed `Failure` for a capacity/lane/shutdown refusal.
	pub async fn Submit(
		&self,

		Base: impl Into<PathBuf>,

		Mode: Mode,
	) -> Result<u64, Failure> {
		let Base = Base.into();

		let (Reply, Response) = oneshot::channel();

		self.Inner
			.Actor
			.send(Command::Submit { Base, Mode, Reply })
			.await
			.map_err(|_| {
				Failure::Refused(
					Record_Kind::Rejected,
					String::from("asset proactor is closed"),
				)
			})?;

		Response.await.map_err(|_| {
			Failure::Refused(
				Record_Kind::Stale,
				String::from("asset proactor dropped the request"),
			)
		})?
	}

	/// Cancel one live job by its job id; `false` when the id is not a live
	/// cancellable job.
	///
	/// # Errors
	///
	/// Returns a closed-session message when the actor is gone.
	pub async fn Cancel(&self, Job: u64) -> Result<bool, String> {
		let (Reply, Response) = oneshot::channel();

		self.Inner
			.Actor
			.send(Command::Cancel { Job, Reply })
			.await
			.map_err(|_| String::from("asset proactor is closed"))?;

		Response
			.await
			.map_err(|_| String::from("asset proactor dropped the request"))
	}

	/// Supersede every live job and in-flight operation and return the new
	/// session generation.
	///
	/// # Errors
	///
	/// Returns a closed-session message when the actor is gone.
	pub async fn Invalidate(&self) -> Result<u64, String> {
		let (Reply, Response) = oneshot::channel();

		self.Inner
			.Actor
			.send(Command::Invalidate { Reply })
			.await
			.map_err(|_| String::from("asset proactor is closed"))?;

		Response
			.await
			.map_err(|_| String::from("asset proactor dropped the request"))
	}
}

/// Spawn one asset materialization session on the current Tokio runtime.
///
/// `Sink` receives typed transition events in outbox order.
pub fn Start(
	Options: Options,

	Sink: impl FnMut(Event) + Send + 'static,
) -> Handle {
	let Options = Options.Normalized();

	let View: Latest<Arc<Snapshot>> = Latest::new(Arc::new(Snapshot {
		Generation: 0,

		Closed: false,

		Jobs_In_Flight: 0,

		Files_In_Flight: 0,

		Copy_In_Flight: 0,

		Stage_In_Flight: 0,

		Pending_Files: 0,

		Progress: Vec::new(),

		Counters: Counters::default(),

		Ledger: Vec::new(),

		Ledger_Dropped: 0,

		Job_Ledger: Vec::new(),

		Job_Ledger_Dropped: 0,

		Runtime: None,
	}));

	let Slot: Actor_Slot = Arc::new(Mutex::new(None));

	let Slot_For_Sink = Arc::clone(&Slot);

	let (Operations, Forward_Task) =
		spawn_operations::<Task_Result, String, Forward, _>(
			Forward,
			Options.Completion_Capacity,
			Options.Copy_Workers + Options.Stage_Workers,
			move |Completion| {
				let Target = Slot_Lock(&Slot_For_Sink).clone();

				let Some(Actor) = Target else {
					return;
				};

				let Retry = Actor.clone();

				match Actor.try_send(Command::Completed(Completion)) {
					Ok(()) => {},

					Err(tokio::sync::mpsc::error::TrySendError::Full(
						Pending,
					)) => {
						// At most `Copy_Workers + Stage_Workers` completions
						// can need this bounded fallback: each in-flight
						// operation settles exactly once.
						let _ = Hosted::Execution::Spawn::Owned(
							Hosted::Execution::Lane::ExecutionLane::Background,
							async move {
								let _ = Retry.send(Pending).await;
							},
						);
					},

					Err(tokio::sync::mpsc::error::TrySendError::Closed(_)) => {
					},
				}
			},
		);

	let (Actor, _Runner) = spawn(
		Owner {
			Options: Options.clone(),

			Operations: Some(Operations),

			Forward_Task: Some(Forward_Task),

			Actor_Slot: Arc::clone(&Slot),

			View: View.clone(),

			Flights: BBTreeMap::new(),

			Jobs: BBTreeMap::new(),

			Job_Order: VecDeque::new(),

			Next_Job: 1,

			Generation: 0,

			Ledger: Ring::new(Options.Ledger),

			Job_Ledger: Ring::new(Options.Job_Ledger),

			Counters: Counters::default(),

			Closed: false,
		},
		Options.Capacity,
		Sink,
	);

	*Slot_Lock(&Slot) = Some(Actor.clone());

	Handle { Inner: Arc::new(Handle_Inner { Actor, View }) }
}

/// Environment switch for the opt-in asset materialization proactor.
pub const Gate_Env: &str = "LAND_REACTOR_ASSETS";

/// Whether the opt-in asset proactor is requested (`LAND_REACTOR_ASSETS`
/// truthy: `1`, `true`, `on`, `yes` or `enabled`). Off by default, so the
/// synchronous loop stays the default path.
pub fn Requested() -> bool {
	Hosted::Environment::Read::String(Gate_Env)
		.is_some_and(|Value| Hosted::Text::Truthy::Fn(&Value))
}

/// Run one materialization through a fresh proactor session on a
/// current-thread runtime, for the synchronous build-script/CLI caller
/// (`Materialize_Static_Application_At::Fn`).
///
/// Returns `None` when already inside a Tokio runtime (a blocking runtime
/// cannot be started from inside one) or when the runtime cannot be built, so
/// the caller falls back to the synchronous loop. Returns `Some(Outcome)`
/// otherwise, with the same success/error contract as the synchronous loop.
pub fn Materialize_Sync(
	Base: &Path,
) -> Option<Result<(), Box<dyn std::error::Error>>> {
	if Hosted::Execution::Runtime::Available() {
		return None;
	}

	let Runtime = match Hosted::Execution::Runtime::Current_Thread() {
		Ok(Runtime) => Runtime,

		Err(_) => return None,
	};

	Some(Hosted::Execution::Runtime::Block_On_Owned(&Runtime, async {
		let Handle = Start(Options::From_Env(), |_| {});

		match Handle.Materialize(Base).await {
			Ok(_Report) => Ok(()),

			Err(Failure) => Err(Box::<dyn std::error::Error>::from(Failure)),
		}
	}))
}

#[cfg(test)]
mod Tests {
	use std::{
		path::{Path, PathBuf},
		sync::{Arc, Mutex as Std_Mutex},
	};

	use super::*;

	/// Build one small fixture with the sibling source trees `Sources` reads.
	fn Fixture(Name: &str) -> (PathBuf, PathBuf) {
		let Root = std::env::temp_dir()
			.join(format!("land-asset-proactor-{Name}-{}", std::process::id()));

		let _ = std::fs::remove_dir_all(&Root);

		let Base = Root.join("Mountain");

		let Sky = Root.join("Sky/Target");

		let Rest = Root.join("Rest/Target/Microsoft/VSCode");

		let Worker = Root.join("Worker/Target");

		std::fs::create_dir_all(Sky.join("assets")).expect("sky assets");

		std::fs::create_dir_all(Sky.join("Static")).expect("sky static");

		std::fs::create_dir_all(Rest.join("out/vs/workbench")).expect("vs");

		std::fs::create_dir_all(Rest.join("extensions/builtin"))
			.expect("extensions");

		std::fs::create_dir_all(Rest.join("node_modules/xterm"))
			.expect("node_modules");

		std::fs::create_dir_all(Worker.join("Worker/CSS")).expect("worker");

		std::fs::create_dir_all(Worker.join("Telemetry")).expect("telemetry");

		std::fs::create_dir_all(&Base).expect("base");

		std::fs::write(Sky.join("index.html"), "<html>land</html>")
			.expect("index");

		std::fs::write(Sky.join("assets/app.js"), "console.log('land');")
			.expect("app");

		std::fs::write(Sky.join("Static/ignored.txt"), "excluded")
			.expect("ignored");

		std::fs::write(Rest.join("out/vs/loader.js"), "define([], () => {});")
			.expect("loader");

		std::fs::write(
			Rest.join("out/vs/workbench/nested.js"),
			"export const nested = 1;",
		)
		.expect("nested");

		std::fs::write(Rest.join("product.json"), "{\"nameShort\":\"Land\"}")
			.expect("product");

		std::fs::write(Rest.join("extensions.manifest.json"), "[]")
			.expect("manifest");

		std::fs::write(
			Rest.join("extensions/builtin/package.json"),
			"{\"name\":\"builtin\"}",
		)
		.expect("package");

		std::fs::write(
			Rest.join("node_modules/xterm/index.js"),
			"module.exports = {};",
		)
		.expect("xterm");

		std::fs::write(Rest.join("node_modules.asar"), "asar").expect("asar");

		std::fs::write(Worker.join("Worker.js"), "self.onmessage = () => {};")
			.expect("worker");

		std::fs::write(Worker.join("Worker/CSS/Load.js"), "export {};")
			.expect("css");

		std::fs::write(Worker.join("Telemetry/Bridge.js"), "export {};")
			.expect("bridge");

		(Root, Base)
	}

	/// Snapshot one tree as sorted `(relative slash path, bytes)` rows.
	fn Tree(Root: &Path) -> Vec<(String, Vec<u8>)> {
		let mut Out: Vec<(String, Vec<u8>)> = Vec::new();

		let mut Stack: Vec<PathBuf> = vec![Root.to_path_buf()];

		while let Some(Dir) = Stack.pop() {
			let Ok(Entries) = std::fs::read_dir(&Dir) else {
				continue;
			};

			for Entry in Entries.flatten() {
				let Path = Entry.path();

				let Ok(Meta) = std::fs::symlink_metadata(&Path) else {
					continue;
				};

				if Meta.is_dir() {
					Stack.push(Path);
				} else {
					let Relative = Path
						.strip_prefix(Root)
						.expect("relative")
						.to_string_lossy()
						.replace('\\', "/");

					Out.push((
						Relative,
						std::fs::read(&Path).expect("read tree file"),
					));
				}
			}
		}

		Out.sort_by(|Left, Right| Left.0.cmp(&Right.0));

		Out
	}

	#[tokio::test]
	async fn materialize_matches_synchronous_tree_and_second_run_skips_everything()
	 {
		let (Root, Base) = Fixture("parity");

		// 1. The default synchronous path (LAND_REACTOR_ASSETS is unset).
		crate::Tauri::Materialize_Static_Application_At::Fn(&Base)
			.expect("sync materialize");

		let Sync_Tree = Tree(&Base.join("Target/frontend"));

		let Sync_Manifest =
			std::fs::read(Base.join("Target/asset-manifest.json"))
				.expect("sync manifest");

		assert!(!Sync_Tree.is_empty(), "fixture produces files");

		assert!(
			Sync_Tree
				.iter()
				.all(|(Path, _)| !Path.starts_with("Static/ignored")),
			"Sky/Target/Static is excluded from the plan"
		);

		// 2. Reset the target and run the same plan through the proactor.
		std::fs::remove_dir_all(Base.join("Target")).expect("reset target");

		let Events: Arc<Std_Mutex<Vec<Event>>> =
			Arc::new(Std_Mutex::new(Vec::new()));

		let Sink = Arc::clone(&Events);

		let Handle = Start(Options::default(), move |Event| {
			Sink.lock().unwrap_or_else(|Each| Each.into_inner()).push(Event);
		});

		let Report =
			Handle.Materialize(&Base).await.expect("proactor materialize");

		assert_eq!(
			Report.Copied,
			Sync_Tree.len(),
			"first proactor run copies every planned file"
		);

		assert_eq!(Report.Skipped_Unchanged, 0);

		assert_eq!(Report.Failed, 0);

		assert_eq!(Report.Files.len(), Sync_Tree.len());

		assert!(Report.Embedded.is_some(), "Materialize runs the embed stage");

		assert_eq!(
			Tree(&Base.join("Target/frontend")),
			Sync_Tree,
			"byte-identical materialized tree"
		);

		assert_eq!(
			std::fs::read(Base.join("Target/asset-manifest.json"))
				.expect("proactor manifest"),
			Sync_Manifest,
			"byte-identical asset manifest"
		);

		// Progress events were delivered in order: Planned, Started, one
		// File_Settled per file, Stage_Started and Settled.
		let Observed =
			Events.lock().unwrap_or_else(|Each| Each.into_inner()).clone();

		assert!(matches!(Observed.first(), Some(Event::Planned { .. })));

		assert!(
			Observed
				.iter()
				.filter(|Each| matches!(Each, Event::File_Settled { .. }))
				.count()
				== Sync_Tree.len()
		);

		assert!(Observed.iter().any(|Each| {
			matches!(Each, Event::Stage_Started { Embed: true, .. })
		}));

		assert!(Observed.iter().any(|Each| {
			matches!(
				Each,
				Event::Settled { Outcome: Record_Kind::Completed, .. }
			)
		}));

		// 3. The second run is fully incremental: every file is skipped and
		// its mtime is preserved.
		let Sample = Base.join("Target/frontend/index.html");

		let Before = std::fs::metadata(&Sample)
			.expect("meta")
			.modified()
			.expect("mtime");

		let Second = Handle
			.Materialize(&Base)
			.await
			.expect("second proactor materialize");

		assert_eq!(Second.Copied, 0);

		assert_eq!(Second.Skipped_Unchanged, Sync_Tree.len());

		assert_eq!(Second.Bytes_Copied, 0);

		assert_eq!(
			std::fs::metadata(&Sample)
				.expect("meta")
				.modified()
				.expect("mtime"),
			Before,
			"unchanged file keeps its mtime"
		);

		let View = Handle.Snapshot();

		assert_eq!(View.Counters.Jobs_Completed, 2);

		assert_eq!(View.Counters.Files_Copied as usize, Sync_Tree.len());

		assert_eq!(View.Counters.Files_Skipped as usize, Sync_Tree.len());

		assert_eq!(View.Jobs_In_Flight, 0);

		assert_eq!(View.Files_In_Flight, 0);

		assert_eq!(View.Pending_Files, 0);

		assert!(View.Progress.is_empty());

		assert_eq!(View.Job_Ledger.len(), 2);

		assert!(
			View.Job_Ledger
				.iter()
				.all(|Each| Each.Outcome == Record_Kind::Completed)
		);

		let _ = std::fs::remove_dir_all(&Root);
	}

	#[tokio::test]
	async fn plan_command_expands_sources_deterministically_and_skips_without_sky()
	 {
		let (Root, Base) = Fixture("plan");

		let Handle = Start(Options::default(), |_| {});

		let Planned = Handle.Plan(&Base).await.expect("plan");

		let Plan::Ready(Ready) = Planned else {
			panic!("expected a ready plan");
		};

		assert_eq!(Ready.Target, Base.join("Target/frontend"));

		assert_eq!(
			Ready.Total_Bytes,
			Ready.Files.iter().map(|Each| Each.Bytes).sum::<u64>()
		);

		assert!(
			Ready
				.Files
				.windows(2)
				.all(|Pair| Pair[0].Destination < Pair[1].Destination),
			"files are sorted by destination"
		);

		assert!(Ready.Files.iter().any(|Each| {
			Each.Destination == "Static/Application/vs/workbench/nested.js"
		}));

		assert!(Ready.Files.iter().any(|Each| {
			Each.Destination == "Static/node_modules/xterm/index.js"
		}));

		assert!(
			Ready.Files.iter().any(|Each| {
				Each.Destination == "Static/node_modules.asar/xterm/index.js"
			}),
			"node_modules is materialized under both names"
		);

		assert!(
			Ready.Files.iter().all(|Each| {
				!Each.Destination.starts_with("Static/ignored")
			})
		);

		assert!(!Ready.Target.exists(), "planning is read-only");

		std::fs::remove_dir_all(Root.join("Sky/Target")).expect("remove sky");

		assert_eq!(
			Handle.Plan(&Base).await.expect("skip plan"),
			Plan::Skipped(Skip_Reason::No_Sky_Target)
		);

		let _ = std::fs::remove_dir_all(&Root);
	}

	#[tokio::test]
	async fn oversized_plan_is_refused_without_copying() {
		let (Root, Base) = Fixture("bound");

		let Handle =
			Start(Options { Max_Files: 2, ..Options::default() }, |_| {});

		let Failure = Handle
			.Materialize(&Base)
			.await
			.expect_err("file bound must refuse");

		assert_eq!(Failure.Kind, Record_Kind::Failed);

		assert!(
			Failure.Message.contains("above the 2 file bound"),
			"{}",
			Failure.Message
		);

		assert!(
			!Base.join("Target/frontend/index.html").exists(),
			"nothing copied"
		);

		let View = Handle.Snapshot();

		assert_eq!(View.Counters.Jobs_Failed, 1);

		assert_eq!(View.Counters.Jobs_Completed, 0);

		assert_eq!(View.Counters.Files_Submitted, 0);

		assert_eq!(View.Counters.Files_Planned, 0);

		assert_eq!(View.Jobs_In_Flight, 0);

		let _ = std::fs::remove_dir_all(&Root);
	}

	#[test]
	fn options_normalize_clamps_every_bound() {
		let Options = Options {
			Capacity: 0,

			Completion_Capacity: 0,

			Copy_Workers: 0,

			Stage_Workers: 0,

			Max_Jobs: 0,

			Max_Files: 0,

			Timeout: Duration::ZERO,

			Ledger: 99_999,

			Job_Ledger: 99_999,
		}
		.Normalized();

		assert_eq!(Options.Capacity, 1);

		assert_eq!(Options.Completion_Capacity, 1);

		assert_eq!(Options.Copy_Workers, 1);

		assert_eq!(Options.Stage_Workers, 1);

		assert_eq!(Options.Max_Jobs, 1);

		assert_eq!(Options.Max_Files, 1);

		assert_eq!(Options.Ledger, 1024);

		assert_eq!(Options.Job_Ledger, 256);

		let Defaults = super::Options::default();

		assert!(
			(1..=Hosted::Execution::Topology::MAX_WORKER_THREADS)
				.contains(&Defaults.Copy_Workers)
		);

		assert!(
			(1..=Hosted::Execution::Topology::MAX_WORKER_THREADS)
				.contains(&Defaults.Stage_Workers)
		);

		assert!((1..=16).contains(&Defaults.Max_Jobs));

		assert!(Defaults.Ledger <= 1024);

		assert!(Defaults.Job_Ledger <= 256);
	}

	#[tokio::test]
	async fn invalidate_supersedes_queued_job_and_late_completion_is_stale() {
		let (Root, Base) = Fixture("stale");

		let Handle = Start(Options::default(), |_| {});

		let (Start_Tx, Start_Rx) = oneshot::channel();

		let (Invalidate_Tx, Invalidate_Rx) = oneshot::channel();

		// Queue both commands before the actor runs: on the current-thread
		// test runtime it drains them in one batch, so Invalidate supersedes
		// the admitted job before its plan operation can settle.
		Handle
			.Inner
			.Actor
			.try_send(Command::Start {
				Base: Base.clone(),
				Mode: Mode::Materialize,
				Reply: Start_Tx,
			})
			.expect("enqueue start");

		Handle
			.Inner
			.Actor
			.try_send(Command::Invalidate { Reply: Invalidate_Tx })
			.expect("enqueue invalidate");

		let Failure = Start_Rx
			.await
			.expect("start reply")
			.expect_err("invalidate must supersede the live job");

		assert_eq!(Failure.Kind, Record_Kind::Invalidated);

		assert!(Failure.Message.contains("superseded"), "{}", Failure.Message);

		assert_eq!(Invalidate_Rx.await.expect("invalidate reply"), 1);

		// The already-admitted plan operation settles later; its completion
		// must be rejected as stale instead of applied to the new generation.
		for _ in 0..4000 {
			if Handle.Snapshot().Counters.Stale >= 1 {
				break;
			}

			tokio::task::yield_now().await;
		}

		let View = Handle.Snapshot();

		assert_eq!(View.Generation, 1);

		assert_eq!(View.Counters.Jobs_Submitted, 1);

		assert_eq!(View.Counters.Jobs_Invalidated, 1);

		assert_eq!(View.Counters.Stale, 1);

		assert_eq!(View.Counters.Jobs_Completed, 0);

		assert_eq!(View.Jobs_In_Flight, 0);

		assert_eq!(View.Files_In_Flight, 0);

		assert!(
			View.Job_Ledger
				.iter()
				.any(|Each| Each.Outcome == Record_Kind::Invalidated)
		);

		assert!(
			View.Ledger
				.iter()
				.any(|Each| Each.Outcome == File_Outcome_Kind::Stale)
		);

		let _ = std::fs::remove_dir_all(&Root);
	}

	#[tokio::test]
	async fn cancel_settles_the_job_as_cancelled() {
		let (Root, Base) = Fixture("cancel");

		let Handle = Start(Options::default(), |_| {});

		let (Start_Tx, Start_Rx) = oneshot::channel();

		let (Cancel_Tx, Cancel_Rx) = oneshot::channel();

		Handle
			.Inner
			.Actor
			.try_send(Command::Start {
				Base: Base.clone(),
				Mode: Mode::Materialize,
				Reply: Start_Tx,
			})
			.expect("enqueue start");

		Handle
			.Inner
			.Actor
			.try_send(Command::Cancel { Job: 1, Reply: Cancel_Tx })
			.expect("enqueue cancel");

		let Failure = Start_Rx
			.await
			.expect("start reply")
			.expect_err("cancel must refuse the live job");

		assert_eq!(Failure.Kind, Record_Kind::Cancelled);

		assert!(Failure.Message.contains("cancelled"), "{}", Failure.Message);

		assert!(
			Cancel_Rx.await.expect("cancel reply"),
			"the live job is cancellable"
		);

		for _ in 0..4000 {
			if Handle.Snapshot().Jobs_In_Flight == 0 {
				break;
			}

			tokio::task::yield_now().await;
		}

		let View = Handle.Snapshot();

		assert_eq!(View.Counters.Jobs_Submitted, 1);

		assert_eq!(View.Counters.Jobs_Cancelled, 1);

		assert_eq!(View.Counters.Jobs_Completed, 0);

		assert_eq!(View.Jobs_In_Flight, 0);

		assert!(
			!Base.join("Target/frontend/index.html").exists(),
			"cancelled before any copy was dispatched"
		);

		// Cancelling an unknown or finished job is a typed false.
		assert!(!Handle.Cancel(1).await.expect("cancel finished"));

		let _ = std::fs::remove_dir_all(&Root);
	}

	#[tokio::test]
	async fn zero_timeout_settles_the_job_timed_out() {
		let (Root, Base) = Fixture("timeout");

		let Handle = Start(
			Options { Timeout: Duration::ZERO, ..Options::default() },
			|_| {},
		);

		let Failure = Handle
			.Materialize(&Base)
			.await
			.expect_err("zero timeout must settle TimedOut");

		assert_eq!(Failure.Kind, Record_Kind::Timed_Out);

		assert!(Failure.Message.contains("deadline"), "{}", Failure.Message);

		let View = Handle.Snapshot();

		assert_eq!(View.Counters.Jobs_Timed_Out, 1);

		assert_eq!(View.Counters.Jobs_Completed, 0);

		assert_eq!(View.Jobs_In_Flight, 0);

		let _ = std::fs::remove_dir_all(&Root);
	}

	#[tokio::test]
	async fn copy_mode_writes_files_without_pruning_or_manifest() {
		let (Root, Base) = Fixture("copy-mode");

		let Stale = Base.join("Target/frontend/stale-from-earlier.txt");

		std::fs::create_dir_all(Stale.parent().expect("parent"))
			.expect("target");

		std::fs::write(&Stale, "stale").expect("stale file");

		let Handle = Start(Options::default(), |_| {});

		let Report = Handle.Run(&Base, Mode::Copy).await.expect("copy mode");

		assert_eq!(Report.Failed, 0);

		assert!(
			Report.Embedded.is_none(),
			"Copy mode never runs the embed stage"
		);

		assert!(Report.Copied > 0);

		assert!(Stale.is_file(), "Copy mode does not prune stale files");

		assert!(
			!Base.join("Target/asset-manifest.json").exists(),
			"Copy mode does not write the manifest"
		);

		let _ = std::fs::remove_dir_all(&Root);
	}

	#[tokio::test]
	async fn identical_concurrent_starts_coalesce_onto_one_job() {
		let (Root, Base) = Fixture("coalesce");

		let Handle = Start(Options::default(), |_| {});

		let (First_Tx, First_Rx) = oneshot::channel();

		let (Second_Tx, Second_Rx) = oneshot::channel();

		Handle
			.Inner
			.Actor
			.try_send(Command::Start {
				Base: Base.clone(),
				Mode: Mode::Materialize,
				Reply: First_Tx,
			})
			.expect("enqueue first");

		Handle
			.Inner
			.Actor
			.try_send(Command::Start {
				Base: Base.clone(),
				Mode: Mode::Materialize,
				Reply: Second_Tx,
			})
			.expect("enqueue second");

		let First = First_Rx.await.expect("first reply").expect("first report");

		let Second =
			Second_Rx.await.expect("second reply").expect("second report");

		assert_eq!(First, Second, "both callers share one outcome");

		assert!(First.Copied > 0);

		let View = Handle.Snapshot();

		assert_eq!(View.Counters.Jobs_Submitted, 1);

		assert_eq!(View.Counters.Coalesced, 1);

		assert_eq!(View.Counters.Jobs_Completed, 1);

		assert_eq!(View.Counters.Files_Copied as usize, First.Copied);

		let _ = std::fs::remove_dir_all(&Root);
	}
}
