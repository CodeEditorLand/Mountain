//! # MountainComposition::Tauri::Asset_Proactor: completion-driven, cancellable asset materialization
//!
//! ## Contract
//!
//! - One single-owner `Reactor` session owns the in-flight operations, live
//!   materialization jobs, session generation, counters, bounded per-file and
//!   per-job outcome ledgers and the `Latest<Arc<Snapshot>>` view. Readers call
//!   `Handle::Struct::Snapshot()` / `Handle::Struct::Subscribe()` (lock-free);
//!   writers call the async `Handle::Struct` methods, which map 1:1 to typed
//!   `Protocol::Command::Enum` values and await a typed reply. The actor loop
//!   never blocks: planning, every file copy and the embed stage each run on
//!   `tokio::task::spawn_blocking` as an `Operations` entry.
//! - `Handle::Struct::Plan(Base)` returns the pure `Asset_Plan::Plan` (the same
//!   `Plan::Of` the synchronous `Materialize_Static_Application_At::Fn` uses)
//!   without writing anything. `Handle::Struct::Materialize(Base)` /
//!   `Handle::Struct::Run(Base, Vocabulary::Mode::Enum)` run one job and await
//!   its typed `Report` or `Failure`; `Handle::Struct::Submit(Base,
//!   Vocabulary::Mode::Enum)` admits a detached job and returns its job id
//!   immediately for `Cancel`/`Snapshot` observation.
//! - `Vocabulary::Mode::Enum::Materialize` copies every planned file and then
//!   runs the existing `Embedded_Assets::Run` (prune stale files, validate
//!   expected destinations, write `Target/asset-manifest.json` change-gated).
//!   It is the asynchronous equivalent of
//!   `Materialize_Static_Application_At::Fn`. `Vocabulary::Mode::Enum::Copy`
//!   runs only the per-file copy stage.
//! - Single-flight: `Start`/`Submit` requests with the same `(Base, Mode)` join
//!   the live job for that key and share its outcome; a cancelling or failing
//!   job is never joined. Distinct bases, modes or generations never share
//!   work.
//! - Bounded worker lanes: `Vocabulary::Lane::Enum::Copy` admits at most
//!   `View::Options::Struct::Copy_Workers` concurrent per-file copies
//!   (programmatic default 4; `View::Options::From_Env::Fn` resolves the
//!   memory-aware `Hosted::Execution::Worker` Asset budget with the
//!   `LAND_ASSET_WORKERS` override); `Vocabulary::Lane::Enum::Stage` admits at
//!   most `View::Options::Struct::Stage_Workers` concurrent plan/embed
//!   operations (default 1). On top, `Operations` is built with `Copy_Workers +
//!   Stage_Workers` permits. At most `View::Options::Struct::Max_Jobs` jobs are
//!   live (default 4) and a plan larger than `View::Options::Struct::Max_Files`
//!   (default 250 000) is refused as a typed `Failure` before anything is
//!   copied. Admission never waits: a full lane, job bound or closed runtime is
//!   a counted, typed `Rejected` refusal.
//! - Incremental and atomic: each file copy is `Asset_Plan::Copy_File`, which
//!   skips an unchanged destination (same size and modified time), replaces a
//!   stale destination of another kind, and writes through a unique sibling
//!   temporary file (copy, explicit source mtime) renamed over the destination.
//!   Re-running a job over an unchanged tree reports `Copied == 0` and every
//!   file `Skipped_Unchanged`.
//! - Every admitted operation is a `Reactor::Operation::Operations` entry with
//!   a generational `RequestKey` and a total deadline
//!   (`View::Options::Struct::Timeout`, applied to the plan, to each single
//!   file copy, and to the embed stage). A copy that settles `Failed` stops the
//!   job from dispatching further files; already in-flight copies are allowed
//!   to settle so the job's report is complete. The job then settles `Failed`;
//!   a `Timed_Out` operation settles the job `Timed_Out`.
//! - Cancellation: `Handle::Struct::Cancel(Job)` stops dispatching pending
//!   files, counts them `Abandoned`, asks `Operations` to cancel every
//!   in-flight operation of the job and settles the job `Cancelled` once those
//!   completions arrive. `Handle::Struct::Invalidate()` increments the session
//!   generation, drains every live job (waiters receive a typed `Invalidated`
//!   failure), cancels every in-flight operation and publishes the new
//!   generation; late completions are recorded as `Stale` and never applied.
//!   `Handle` drop and `Protocol::Command::Enum::Shutdown` do the same
//!   supersede, then drop the `Operations` handle, abort the forwarding
//!   proactor and release the stored self-handle so the actor task drains and
//!   ends. `Drop` uses `try_current()` and never panics.
//! - Outcomes are a closed vocabulary (`Vocabulary::Record_Kind::Enum` for jobs
//!   and stages, `Vocabulary::File_Outcome_Kind::Enum` for files); every
//!   settled file and every settled job is appended to its `Ring` bounded by
//!   `View::Options::Struct::Ledger` (default 128) and
//!   `View::Options::Struct::Job_Ledger` (default 32); evictions are counted.
//!   Counters cover jobs, files, bytes, stages, coalesced, rejected, stale and
//!   invalidated. Events mirror transitions through the actor `Outbox`:
//!   `Planned`, `Started`, `Coalesced`, `File_Settled`, `Stage_Started`,
//!   `Settled`, `Stale`, `Rejected`, `Invalidated`, `Shutdown`.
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
//! - `Entry::Start::Fn` requires a Tokio runtime context (it spawns the actor
//!   and the forwarding proactor), exactly like `Actor::spawn`.
//!   `Handle::Struct::Snapshot()`, `Handle::Struct::Subscribe()` and
//!   `Handle::Struct::is_closed()` need no runtime.
//! - Cancellation is cooperative at operation boundaries: `Operations::cancel`
//!   and a deadline settle the entry and release its permit immediately, but an
//!   already-running blocking copy/plan/embed task is not preempted; it
//!   finishes its current unit of work and its late result is discarded.
//! - `View::Options::Struct::Timeout` bounds one operation, not the whole job:
//!   a job of many files each completing within the deadline is not cut off. A
//!   whole-job deadline would need a timer owner and is deferred.
//! - The bounded ledgers keep per-file / per-job outcome summaries, not file
//!   contents; the full `Report::Struct.Files` is returned to the waiting
//!   caller (and is bounded by `View::Options::Struct::Max_Files`).
//! - Dropping the last `Handle::Struct` outside a Tokio runtime sends
//!   `Protocol::Command::Enum::Shutdown` with `try_send` (best effort); if the
//!   mailbox is full the actor drains the queued commands and ends when the
//!   runtime is torn down.
//! - `Handle::Struct::Submit` returns the job id but does not retain finished
//!   reports: detached jobs are observed through `Handle::Struct::Snapshot`,
//!   `Handle::Struct::Subscribe`, the event sink and the bounded job ledger.
//!
//! ## Hierarchy
//!
//! - `Vocabulary`: `Mode`, `Lane`, `Phase`, `Record_Kind` and
//!   `File_Outcome_Kind`, each a nameless closed enum with its method leaf.
//! - `Outcome`: typed result rows (`File_Record`, `Report`, `Failure`), bounded
//!   ledger rows (`Record`, `Job_Record`), and the `File_Record_From` operation
//!   fold.
//! - `View`: `Options` and its `Default`/`Normalized`/`From_Env` leaves plus
//!   `Counters`, `Job_View` and `Snapshot`.
//! - `Protocol`: typed `Command` and transition `Event` enums.
//! - `Session`: operation `Task_Result`, `Flight_Kind`, `Flight`, `Job`,
//!   `Start_Reply`, `Forward`, `Actor_Slot`, `Slot_Lock` and the single-owner
//!   `Owner` state machine with its `Report_Of`, `View`, `Job`, `Dispatch`,
//!   `Command`, `Completion` and `ImplReactor` children.
//! - `Handle`: the public cloneable handle (`Struct`) with its `Inner`,
//!   `Snapshot`, `Subscribe`, `IsClosed`, `Plan`, `Run`, `Materialize`,
//!   `Submit`, `Cancel` and `Invalidate` leaves.
//! - `Entry`: `Start`, the `Gate_Env` switch, `Requested` and
//!   `Materialize_Sync`.
//! - `Test`: one leaf per unit test plus `Fixture` and `Tree` helpers.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod Vocabulary;

pub mod Outcome;

pub mod View;

pub mod Protocol;

pub mod Session;

pub mod Handle;

pub mod Entry;

#[cfg(test)]
mod Test;
