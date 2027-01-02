//! # LibraryMountain::IPC::WindServiceHandlers::ExtensionManagement::InstallProactor::Test: deterministic proactor tests
//!
//! ## Contract
//!
//! - Every test runs on the one shared Tokio runtime (`Shared::Get()`), never a
//!   per-test runtime, and drives synthetic gated `Work` handlers: no test
//!   performs gallery network I/O, touches the extension cache or installs a
//!   VSIX.
//! - Gating uses an unbounded "started" channel plus a `tokio::sync::Notify`
//!   release permit, so ordering assertions are channel-synchronised rather
//!   than sleep-based; the only wall-clock bound is the outer safety timeout.
//! - The suite covers single-flight coalescing and one commit per flight,
//!   failure message preservation and ledger/counter/event evidence, bounded
//!   FIFO queue and overload refusal, queued/preparing cancellation, the
//!   cancelled-prepare-never-commits race, non-cancellable running commits,
//!   total prepare timeout, stale completion rejection, waiter bounds with
//!   detached callers, shutdown, and opt-in bounded outer retry.
//!
//! ## Limits
//!
//! - These tests are authored but were not run while builds were paused; they
//!   compile only under `cfg(all(test, feature = "ReactorExtensionState"))`.
//! - The coordinator-level race tests construct `Coordinator` directly and pass
//!   `operations: None`, so they prove the owner's stale/cancel decision
//!   without starting a real operation task.

/// Run one async test body on the shared runtime under an outer safety
/// timeout so a broken test fails instead of hanging the suite.
fn Run<F: std::future::Future<Output = ()>>(Future: F) {
	Shared::Get().block_on(async move {
		tokio::time::timeout(Duration::from_secs(10), Future)
			.await
			.expect("proactor test timed out");
	});
}

/// Channel-synchronised handler gate: `Started` fires when a handler begins,
/// `Release` lets the currently waiting handler resolve.
struct Gate {
	started: UnboundedSender<()>,

	release: Arc<Notify>,
}

impl Gate {
	fn New() -> (Self, UnboundedReceiver<()>) {
		let (started, receiver) = unbounded_channel();

		(Self { started, release: Arc::new(Notify::new()) }, receiver)
	}

	fn Release(&self) { self.release.notify_one(); }

	fn Prepare(&self, result: Result<Reply, Failure>) -> Prepare_Handler {
		let started = self.started.clone();

		let release = self.release.clone();

		Arc::new(move |_attempt: u32| -> Box_Future<Result<Reply, Failure>> {
			let result = result.clone();

			let started = started.clone();

			let release = release.clone();

			Box::pin(async move {
				let _ = started.send(());

				release.notified().await;

				result
			})
		})
	}

	fn Commit(&self, result: Result<Reply, Failure>) -> Commit_Handler {
		let started = self.started.clone();

		let release = self.release.clone();

		Arc::new(
			move |_plan: InstallPlan| -> Box_Future<Result<Reply, Failure>> {
				let result = result.clone();

				let started = started.clone();

				let release = release.clone();

				Box::pin(async move {
					let _ = started.send(());

					release.notified().await;

					result
				})
			},
		)
	}
}

/// Build a test install plan.
fn Plan() -> InstallPlan {
	InstallPlan {
		VsixPath: PathBuf::from("C:/cache/publisher.ext-1.0.0.vsix"),

		RequestedPlatform: None,
	}
}

/// Build a test gallery key.
fn Key(kind: Kind, identifier: &str, version: &str) -> FlightKey {
	FlightKey::Gallery(kind, identifier, version, "", "opts")
}

/// Two callers for the same install key coalesce onto one prepare and one
/// commit; both receive the same envelope and the ledger/counters/events
/// record exactly one settlement.
#[test]
fn single_flight_coalesces_duplicate_install_and_commits_once() {
	Run(async {
		let runtime = Runtime::New(
			Configuration::default()
				.With_Max_In_Flight(2)
				.With_Timeout(Duration::from_secs(5)),
		);

		let mut completions = runtime.Completions();

		let key = FlightKey::Gallery(
			Kind::Install,
			"Publisher.Name",
			"1.2.3",
			"",
			"pv=;pd=;pre=true;compat=false",
		);

		let envelope = json!({
			"identifier": { "id": "publisher.name" },
			"location": "file:///ext",
		});

		let (prepare_gate, mut prepare_started) = Gate::New();

		let (commit_gate, mut commit_started) = Gate::New();

		let first = Work::Install(
			key.clone(),
			prepare_gate.Prepare(Ok(Reply::Prepared(Plan()))),
			commit_gate.Commit(Ok(Reply::Value(envelope.clone()))),
		);

		let (duplicate_gate, mut duplicate_started) = Gate::New();

		let duplicate = Work::Install(
			key.clone(),
			duplicate_gate.Prepare(Ok(Reply::Prepared(Plan()))),
			duplicate_gate.Commit(Ok(Reply::Value(json!("duplicate")))),
		);

		let first_ticket = runtime.Submit(first).expect("first admitted");

		assert!(!first_ticket.Coalesced());

		prepare_started.recv().await.expect("prepare started");

		let second_ticket =
			runtime.Submit(duplicate).expect("duplicate coalesced");

		assert!(second_ticket.Coalesced());

		assert_eq!(second_ticket.Key(), &key);

		assert!(
			duplicate_started.try_recv().is_err(),
			"duplicate caller must not start its own work"
		);

		let snapshot = runtime.Snapshot();

		assert_eq!(snapshot.active.len(), 1);

		assert_eq!(snapshot.active[0].stage, Stage::Preparing);

		assert_eq!(snapshot.active[0].waiters, 2);

		assert!(snapshot.queued.is_empty());

		prepare_gate.Release();

		commit_started.recv().await.expect("commit started");

		let snapshot = runtime.Snapshot();

		assert_eq!(snapshot.active.len(), 1);

		assert_eq!(snapshot.active[0].stage, Stage::Committing);

		assert_eq!(snapshot.active_prepares, 0);

		assert_eq!(snapshot.active_commits, 1);

		commit_gate.Release();

		let (first_outcome, second_outcome) =
			tokio::join!(first_ticket.Wait(), second_ticket.Wait());

		assert_eq!(first_outcome, Outcome::Delivered(envelope.clone()));

		assert_eq!(second_outcome, Outcome::Delivered(envelope.clone()));

		let event = completions.recv().await.expect("settlement event");

		assert_eq!(event.outcome, OutcomeLabel::Delivered);

		assert_eq!(event.stage, Stage::Committing);

		assert_eq!(event.waiters, 2);

		let metrics = runtime.Metrics();

		assert_eq!(metrics.submitted.Value(), 1);

		assert_eq!(metrics.coalesced.Value(), 1);

		assert_eq!(metrics.admitted.Value(), 1);

		assert_eq!(metrics.commits_started.Value(), 1);

		assert_eq!(metrics.completed.Value(), 1);

		assert_eq!(metrics.failed.Value(), 0);

		let snapshot = runtime.Snapshot();

		assert!(snapshot.active.is_empty());

		assert!(snapshot.queued.is_empty());

		assert_eq!(snapshot.active_prepares, 0);

		assert_eq!(snapshot.active_commits, 0);

		assert_eq!(
			snapshot.last.as_ref().map(|last| last.outcome),
			Some(OutcomeLabel::Delivered)
		);

		let ledger = runtime.Ledger();

		assert_eq!(ledger.len(), 1);

		assert_eq!(ledger[0].outcome, OutcomeLabel::Delivered);

		assert_eq!(ledger[0].stage, Stage::Committing);
	});
}

/// A prepare failure keeps its original error message in the waiter outcome
/// and in `Into_Result`, and is recorded in the ledger, counters and event.
#[test]
fn download_failure_preserves_message_and_records_ledger() {
	Run(async {
		let runtime = Runtime::New(
			Configuration::default().With_Timeout(Duration::from_secs(5)),
		);

		let mut completions = runtime.Completions();

		let key = Key(Kind::Download, "publisher.ext", "1.0.0");

		let message = String::from(
			"gallery: metadata request failed for `publisher.ext`: \
			 connection reset",
		);

		let (gate, _started) = Gate::New();

		let work = Work::Download(
			key.clone(),
			gate.Prepare(Err(Failure {
				stage: Stage::Preparing,

				message: message.clone(),
			})),
		);

		gate.Release();

		let ticket = runtime.Submit(work).expect("admitted");

		let outcome = ticket.Wait().await;

		assert_eq!(
			outcome,
			Outcome::Failed(Failure {
				stage: Stage::Preparing,

				message: message.clone(),
			})
		);

		assert_eq!(outcome.Into_Result(), Err(message.clone()));

		let event = completions.recv().await.expect("failure event");

		assert_eq!(event.outcome, OutcomeLabel::Failed);

		assert_eq!(event.stage, Stage::Preparing);

		assert_eq!(event.detail.as_deref(), Some(message.as_str()));

		let metrics = runtime.Metrics();

		assert_eq!(metrics.failed.Value(), 1);

		assert_eq!(metrics.completed.Value(), 0);

		let snapshot = runtime.Snapshot();

		assert!(snapshot.active.is_empty());

		assert_eq!(
			snapshot.last.as_ref().map(|last| last.outcome),
			Some(OutcomeLabel::Failed)
		);

		let ledger = runtime.Ledger();

		assert_eq!(ledger.len(), 1);

		assert_eq!(ledger[0].outcome, OutcomeLabel::Failed);

		assert_eq!(ledger[0].detail.as_deref(), Some(message.as_str()));
	});
}

/// The queue is bounded and FIFO: one active flight, one queued flight, a
/// third submission is refused with `Overloaded` and never starts; releasing
/// the active flight admits the queued one.
#[test]
fn bounded_queue_admits_fifo_and_refuses_when_full() {
	Run(async {
		let runtime = Runtime::New(
			Configuration::default()
				.With_Max_In_Flight(1)
				.With_Max_Queue(1)
				.With_Timeout(Duration::from_secs(5)),
		);

		let mut completions = runtime.Completions();

		let (gate_a, mut started_a) = Gate::New();

		let (gate_b, mut started_b) = Gate::New();

		let (gate_c, mut started_c) = Gate::New();

		let key_a = Key(Kind::Download, "publisher.a", "1.0.0");

		let key_b = Key(Kind::Download, "publisher.b", "1.0.0");

		let key_c = Key(Kind::Download, "publisher.c", "1.0.0");

		let work_a = Work::Download(
			key_a.clone(),
			gate_a.Prepare(Ok(Reply::Value(json!("file:///a.vsix")))),
		);

		let work_b = Work::Download(
			key_b.clone(),
			gate_b.Prepare(Ok(Reply::Value(json!("file:///b.vsix")))),
		);

		let work_c = Work::Download(
			key_c.clone(),
			gate_c.Prepare(Ok(Reply::Value(json!("file:///c.vsix")))),
		);

		let ticket_a = runtime.Submit(work_a).expect("a admitted");

		started_a.recv().await.expect("a started");

		let ticket_b = runtime.Submit(work_b).expect("b queued");

		assert!(ticket_b.Request().is_none());

		let snapshot = runtime.Snapshot();

		assert_eq!(snapshot.queued.len(), 1);

		assert_eq!(snapshot.queued[0].key, key_b);

		assert_eq!(snapshot.queued[0].stage, Stage::Queued);

		assert_eq!(
			(match runtime.Submit(work_c) {
				Ok(_) => {
					panic!(
						"third flight must be refused while the queue is full"
					)
				},

				Err(outcome) => outcome,
			}),
			Outcome::Gap(InstallGap::Overloaded {
				max_in_flight: 1,

				max_queue: 1,
			})
		);

		assert!(
			started_c.try_recv().is_err(),
			"refused flight must never start"
		);

		let metrics = runtime.Metrics();

		assert_eq!(metrics.submitted.Value(), 2);

		assert_eq!(metrics.admitted.Value(), 1);

		assert_eq!(metrics.queued.Value(), 1);

		assert_eq!(metrics.rejected_queue_full.Value(), 1);

		gate_a.Release();

		assert_eq!(
			ticket_a.Wait().await,
			Outcome::Delivered(json!("file:///a.vsix"))
		);

		assert_eq!(
			completions.recv().await.expect("a settled").flight,
			Some(key_a.clone())
		);

		started_b.recv().await.expect("b admitted after a released its permit");

		let snapshot = runtime.Snapshot();

		assert_eq!(snapshot.active.len(), 1);

		assert_eq!(snapshot.active[0].key, key_b);

		assert!(snapshot.queued.is_empty());

		gate_b.Release();

		assert_eq!(
			ticket_b.Wait().await,
			Outcome::Delivered(json!("file:///b.vsix"))
		);

		assert_eq!(
			completions.recv().await.expect("b settled").flight,
			Some(key_b.clone())
		);

		let metrics = runtime.Metrics();

		assert_eq!(metrics.completed.Value(), 2);

		assert_eq!(metrics.admitted.Value(), 2);

		assert!(runtime.Snapshot().active.is_empty());

		assert_eq!(runtime.In_Flight(), 0);
	});
}

/// Cancelling a queued flight removes it immediately; cancelling a preparing
/// flight settles it `Cancelled`; cancelling an unknown key is `Not_Found`.
#[test]
fn cancel_removes_queued_and_settles_preparing_flights() {
	Run(async {
		let runtime = Runtime::New(
			Configuration::default()
				.With_Max_In_Flight(1)
				.With_Max_Queue(2)
				.With_Timeout(Duration::from_secs(5)),
		);

		let mut completions = runtime.Completions();

		let (gate_a, mut started_a) = Gate::New();

		let (gate_b, _started_b) = Gate::New();

		let key_a = Key(Kind::Download, "publisher.a", "");

		let key_b = Key(Kind::Download, "publisher.b", "");

		let ticket_a = runtime
			.Submit(Work::Download(
				key_a.clone(),
				gate_a.Prepare(Ok(Reply::Value(json!("file:///a.vsix")))),
			))
			.expect("a admitted");

		started_a.recv().await.expect("a started");

		let ticket_b = runtime
			.Submit(Work::Download(
				key_b.clone(),
				gate_b.Prepare(Ok(Reply::Value(json!("file:///b.vsix")))),
			))
			.expect("b queued");

		assert_eq!(runtime.Cancel(&key_b).await, CancelOutcome::Cancelled);

		assert_eq!(ticket_b.Wait().await, Outcome::Cancelled);

		let queued_event =
			completions.recv().await.expect("queued cancel event");

		assert_eq!(queued_event.flight, Some(key_b.clone()));

		assert_eq!(queued_event.stage, Stage::Queued);

		assert_eq!(queued_event.outcome, OutcomeLabel::Cancelled);

		assert_eq!(runtime.Cancel(&key_a).await, CancelOutcome::Cancelled);

		assert_eq!(ticket_a.Wait().await, Outcome::Cancelled);

		let preparing_event =
			completions.recv().await.expect("prepare cancel event");

		assert_eq!(preparing_event.flight, Some(key_a.clone()));

		assert_eq!(preparing_event.stage, Stage::Preparing);

		assert_eq!(preparing_event.outcome, OutcomeLabel::Cancelled);

		assert_eq!(runtime.Cancel(&key_a).await, CancelOutcome::Not_Found);

		let metrics = runtime.Metrics();

		assert_eq!(metrics.cancelled.Value(), 2);

		assert_eq!(metrics.completed.Value(), 0);

		assert!(runtime.Snapshot().active.is_empty());

		assert!(runtime.Snapshot().queued.is_empty());

		gate_a.Release();

		gate_b.Release();
	});
}

/// Cancelling a preparing install settles it `Cancelled` and its prepared
/// result is never handed to a commit, even if the prepare handler is
/// released afterwards.
#[test]
fn cancel_during_prepare_never_commits() {
	Run(async {
		let runtime = Runtime::New(
			Configuration::default().With_Timeout(Duration::from_secs(5)),
		);

		let key = Key(Kind::Install, "publisher.ext", "1.0.0");

		let (prepare_gate, mut prepare_started) = Gate::New();

		let (commit_gate, mut commit_started) = Gate::New();

		let ticket = runtime
			.Submit(Work::Install(
				key.clone(),
				prepare_gate.Prepare(Ok(Reply::Prepared(Plan()))),
				commit_gate.Commit(Ok(Reply::Value(json!({ "ok": true })))),
			))
			.expect("admitted");

		prepare_started.recv().await.expect("prepare started");

		assert_eq!(runtime.Cancel(&key).await, CancelOutcome::Cancelled);

		assert_eq!(ticket.Wait().await, Outcome::Cancelled);

		prepare_gate.Release();

		commit_gate.Release();

		for _ in 0..16 {
			tokio::task::yield_now().await;
		}

		assert!(
			commit_started.try_recv().is_err(),
			"a cancelled prepare must never start its commit"
		);

		let metrics = runtime.Metrics();

		assert_eq!(metrics.commits_started.Value(), 0);

		assert_eq!(metrics.cancelled.Value(), 1);

		assert_eq!(metrics.completed.Value(), 0);

		assert!(runtime.Snapshot().active.is_empty());
	});
}

/// Owner-level race: a `Completed(Prepared)` completion that arrives after
/// cancellation was requested is discarded as `Cancelled`; no commit is
/// admitted and the waiter resolves `Cancelled`.
#[test]
fn completed_prepare_is_discarded_when_cancelled_before_commit() {
	Run(async {
		let config = Configuration::default();

		let mut coordinator = Coordinator::New(&config);

		let latest: Latest<Arc<Snapshot>> =
			Latest::new(Arc::new(Snapshot::default()));

		let mut slab: RequestSlab<()> = RequestSlab::new();

		let request = slab.insert(());

		let key = Key(Kind::Install, "publisher.ext", "1.0.0");

		let (prepare_gate, _prepare_started) = Gate::New();

		let (commit_gate, mut commit_started) = Gate::New();

		let work = Work::Install(
			key.clone(),
			prepare_gate.Prepare(Ok(Reply::Prepared(Plan()))),
			commit_gate.Commit(Ok(Reply::Value(json!({ "ok": true })))),
		);

		let (waiter, mut receiver) = oneshot::channel();

		let mut flight = Flight::New(work, waiter);

		flight.request = Some(request);

		flight.stage = Stage::Preparing;

		assert!(flight.Cancelled.Cancel());

		coordinator.request_index.insert(request, key.clone());

		coordinator.active.insert(key.clone(), flight);

		coordinator.active_prepares = 1;

		let mut out = Outbox::<CompletionEvent>::new();

		coordinator.On_Completion(
			Completion {
				key: request,

				outcome: OperationOutcome::Completed(Reply::Prepared(Plan())),
			},
			None,
			&config,
			&latest,
			&mut out,
		);

		let events: Vec<CompletionEvent> = out.into_iter().collect();

		assert_eq!(events.len(), 1);

		assert_eq!(events[0].outcome, OutcomeLabel::Cancelled);

		assert_eq!(events[0].stage, Stage::Preparing);

		assert_eq!(
			receiver.try_recv().expect("waiter settled"),
			Outcome::Cancelled
		);

		assert_eq!(coordinator.counters.cancelled.Value(), 1);

		assert_eq!(coordinator.counters.commits_started.Value(), 0);

		assert!(coordinator.active.is_empty());

		assert_eq!(coordinator.active_prepares, 0);

		assert!(commit_started.try_recv().is_err());

		assert_eq!(
			latest.borrow().last.as_ref().map(|last| last.outcome),
			Some(OutcomeLabel::Cancelled)
		);
	});
}

/// Once a commit has started, cancellation reports `Commit_In_Progress` (and
/// `Cancel_All` reports it as left running) and the commit still settles its
/// waiter with the installed envelope.
#[test]
fn running_commit_is_not_cancellable_and_settles_its_waiters() {
	Run(async {
		let runtime = Runtime::New(
			Configuration::default().With_Timeout(Duration::from_secs(5)),
		);

		let mut completions = runtime.Completions();

		let key = Key(Kind::Install, "publisher.ext", "1.0.0");

		let (prepare_gate, mut prepare_started) = Gate::New();

		let (commit_gate, mut commit_started) = Gate::New();

		let envelope = json!({ "identifier": { "id": "publisher.ext" } });

		let ticket = runtime
			.Submit(Work::Install(
				key.clone(),
				prepare_gate.Prepare(Ok(Reply::Prepared(Plan()))),
				commit_gate.Commit(Ok(Reply::Value(envelope.clone()))),
			))
			.expect("admitted");

		prepare_started.recv().await.expect("prepare started");

		prepare_gate.Release();

		commit_started.recv().await.expect("commit started");

		assert_eq!(
			runtime.Cancel(&key).await,
			CancelOutcome::Commit_In_Progress
		);

		assert_eq!(
			runtime.Cancel_All().await,
			CancelReport { queued: 0, preparing: 0, commits_left_running: 1 }
		);

		let snapshot = runtime.Snapshot();

		assert_eq!(snapshot.active.len(), 1);

		assert_eq!(snapshot.active[0].stage, Stage::Committing);

		assert_eq!(runtime.Metrics().deferred_cancels.Value(), 2);

		commit_gate.Release();

		assert_eq!(ticket.Wait().await, Outcome::Delivered(envelope.clone()));

		let event = completions.recv().await.expect("commit settled");

		assert_eq!(event.outcome, OutcomeLabel::Delivered);

		assert_eq!(event.stage, Stage::Committing);

		let metrics = runtime.Metrics();

		assert_eq!(metrics.completed.Value(), 1);

		assert_eq!(metrics.cancelled.Value(), 0);

		assert_eq!(metrics.commits_started.Value(), 1);
	});
}

/// The prepare stage has one total deadline: a stuck prepare settles
/// `TimedOut` and never reaches its commit.
#[test]
fn prepare_timeout_settles_timed_out_without_commit() {
	Run(async {
		let runtime = Runtime::New(
			Configuration::default().With_Timeout(Duration::from_millis(40)),
		);

		let mut completions = runtime.Completions();

		let key = Key(Kind::Install, "publisher.slow", "1.0.0");

		let (prepare_gate, _prepare_started) = Gate::New();

		let (commit_gate, mut commit_started) = Gate::New();

		assert_eq!(
			runtime
				.Submit(Work::Install(
					key.clone(),
					prepare_gate.Prepare(Ok(Reply::Prepared(Plan()))),
					commit_gate.Commit(Ok(Reply::Value(json!({ "ok": true })))),
				))
				.expect("admitted")
				.Wait()
				.await,
			Outcome::TimedOut
		);

		let event = completions.recv().await.expect("timeout event");

		assert_eq!(event.outcome, OutcomeLabel::TimedOut);

		assert_eq!(event.stage, Stage::Preparing);

		let metrics = runtime.Metrics();

		assert_eq!(metrics.timed_out.Value(), 1);

		assert_eq!(metrics.commits_started.Value(), 0);

		assert!(commit_started.try_recv().is_err());

		assert!(runtime.Snapshot().active.is_empty());
	});
}

/// A completion whose request key is not the current request of a live flight
/// is counted stale, recorded in the ledger and emitted as `Stale`; it never
/// resolves the current flight's waiters or changes its request key.
#[test]
fn stale_completion_is_rejected_without_touching_the_current_flight() {
	Run(async {
		let config = Configuration::default();

		let mut coordinator = Coordinator::New(&config);

		let latest: Latest<Arc<Snapshot>> =
			Latest::new(Arc::new(Snapshot::default()));

		let mut slab: RequestSlab<()> = RequestSlab::new();

		let current = slab.insert(());

		let stale = slab.insert(());

		let key = Key(Kind::Download, "publisher.ext", "1.0.0");

		let (gate, _started) = Gate::New();

		let work = Work::Download(
			key.clone(),
			gate.Prepare(Ok(Reply::Value(json!("file:///current.vsix")))),
		);

		let (waiter, mut receiver) = oneshot::channel();

		let mut flight = Flight::New(work, waiter);

		flight.request = Some(current);

		flight.stage = Stage::Preparing;

		coordinator.request_index.insert(current, key.clone());

		coordinator.active.insert(key.clone(), flight);

		coordinator.active_prepares = 1;

		let mut out = Outbox::<CompletionEvent>::new();

		coordinator.On_Completion(
			Completion {
				key: stale,

				outcome: OperationOutcome::Completed(Reply::Value(json!(
					"file:///stale.vsix"
				))),
			},
			None,
			&config,
			&latest,
			&mut out,
		);

		let events: Vec<CompletionEvent> = out.into_iter().collect();

		assert_eq!(events.len(), 1);

		assert_eq!(events[0].outcome, OutcomeLabel::Stale);

		assert_eq!(events[0].key, Some(stale));

		assert_eq!(events[0].flight, None);

		assert_eq!(coordinator.counters.stale.Value(), 1);

		assert_eq!(coordinator.counters.completed.Value(), 0);

		assert_eq!(coordinator.active.len(), 1);

		assert_eq!(
			coordinator.active.get(&key).and_then(|flight| flight.request),
			Some(current)
		);

		assert!(
			receiver.try_recv().is_err(),
			"stale completion must not resolve the current flight's waiters"
		);

		assert!(coordinator.last.is_none());

		assert_eq!(
			coordinator.ledger.iter().last().map(|entry| entry.outcome),
			Some(OutcomeLabel::Stale)
		);

		assert_eq!(latest.borrow().sequence, 1);
	});
}

/// The per-flight waiter bound is enforced, and dropping one coalesced
/// ticket detaches only that caller: the shared flight still settles the
/// remaining waiter.
#[test]
fn waiter_bound_is_enforced_and_dropping_one_ticket_keeps_the_shared_flight() {
	Run(async {
		let runtime = Runtime::New(
			Configuration::default()
				.With_Max_In_Flight(1)
				.With_Max_Waiters(2)
				.With_Timeout(Duration::from_secs(5)),
		);

		let mut completions = runtime.Completions();

		let key = Key(Kind::Download, "publisher.ext", "");

		let (gate, mut started) = Gate::New();

		let first = runtime
			.Submit(Work::Download(
				key.clone(),
				gate.Prepare(Ok(Reply::Value(json!("file:///shared.vsix")))),
			))
			.expect("first admitted");

		started.recv().await.expect("started");

		let second = runtime
			.Submit(Work::Download(
				key.clone(),
				gate.Prepare(Ok(Reply::Value(json!("file:///unused.vsix")))),
			))
			.expect("second coalesced");

		assert!(second.Coalesced());

		assert_eq!(
			(match runtime.Submit(Work::Download(
				key.clone(),
				gate.Prepare(Ok(Reply::Value(json!("file:///unused.vsix")))),
			)) {
				Ok(_) => panic!("third waiter must be refused"),

				Err(outcome) => outcome,
			}),
			Outcome::Gap(InstallGap::WaiterLimit { max_waiters: 2 })
		);

		assert_eq!(runtime.Metrics().rejected_waiters.Value(), 1);

		drop(second);

		gate.Release();

		assert_eq!(
			first.Wait().await,
			Outcome::Delivered(json!("file:///shared.vsix"))
		);

		assert_eq!(completions.recv().await.expect("settled").waiters, 2);

		let metrics = runtime.Metrics();

		assert_eq!(metrics.completed.Value(), 1);

		assert_eq!(metrics.coalesced.Value(), 1);
	});
}

/// Shutdown cancels queued and preparing flights, leaves nothing active and
/// refuses later submissions with `Gap::Closed`.
#[test]
fn shutdown_cancels_queued_and_preparing_and_refuses_new_work() {
	Run(async {
		let runtime = Runtime::New(
			Configuration::default()
				.With_Max_In_Flight(1)
				.With_Max_Queue(2)
				.With_Timeout(Duration::from_secs(5)),
		);

		let (gate_a, mut started_a) = Gate::New();

		let (gate_b, _started_b) = Gate::New();

		let key_a = Key(Kind::Download, "publisher.a", "");

		let key_b = Key(Kind::Download, "publisher.b", "");

		let ticket_a = runtime
			.Submit(Work::Download(
				key_a.clone(),
				gate_a.Prepare(Ok(Reply::Value(json!("file:///a.vsix")))),
			))
			.expect("a admitted");

		started_a.recv().await.expect("a started");

		let ticket_b = runtime
			.Submit(Work::Download(
				key_b.clone(),
				gate_b.Prepare(Ok(Reply::Value(json!("file:///b.vsix")))),
			))
			.expect("b queued");

		assert_eq!(
			runtime.Shutdown().await,
			CancelReport { queued: 1, preparing: 1, commits_left_running: 0 }
		);

		assert!(runtime.Is_Closed());

		assert_eq!(ticket_b.Wait().await, Outcome::Cancelled);

		assert_eq!(ticket_a.Wait().await, Outcome::Cancelled);

		assert_eq!(
			(match runtime.Submit(Work::Download(
				key_a.clone(),
				gate_a.Prepare(Ok(Reply::Value(json!("file:///a.vsix")))),
			)) {
				Ok(_) => panic!("a closed runtime must refuse new work"),

				Err(outcome) => outcome,
			}),
			Outcome::Gap(InstallGap::Closed)
		);

		assert_eq!(runtime.Metrics().rejected_closed.Value(), 1);

		let snapshot = runtime.Snapshot();

		assert!(snapshot.closed);

		assert!(snapshot.active.is_empty());

		assert!(snapshot.queued.is_empty());
	});
}

/// Outer prepare retries are opt-in and bounded: with `With_Attempts(2, ..)`
/// a first-attempt prepare failure is retried once and the second attempt's
/// value is delivered; `Operations` counts the retry.
#[test]
fn outer_retry_is_opt_in_and_bounded() {
	Run(async {
		let runtime = Runtime::New(
			Configuration::default()
				.With_Timeout(Duration::from_secs(5))
				.With_Attempts(2, Duration::ZERO),
		);

		let key = Key(Kind::Download, "publisher.flaky", "");

		let attempts = Arc::new(AtomicU32::new(0));

		let attempts_for_handler = attempts.clone();

		assert_eq!(
			runtime
				.Submit(Work::Download(key, {
					let Eliminated: Prepare_Handler = Arc::new(
			move |_attempt:u32| -> Box_Future<Result<Reply, Failure>> {
				let attempts = attempts_for_handler.clone();

				Box::pin(async move {

					if (attempts.fetch_add(1, Ordering::SeqCst) + 1) == 1 {
						Err(Failure {
							stage:Stage::Preparing,

							message:String::from("transient prepare failure"),
						})
					} else {
						Ok(Reply::Value(json!("file:///retried.vsix")))
					}
				})
			},
		);

					Eliminated
				}))
				.expect("admitted")
				.Wait()
				.await,
			Outcome::Delivered(json!("file:///retried.vsix"))
		);

		assert_eq!(attempts.load(Ordering::SeqCst), 2);

		let metrics = runtime.Metrics();

		assert_eq!(metrics.completed.Value(), 1);

		assert_eq!(metrics.failed.Value(), 0);

		assert_eq!(metrics.operations.retries.Value(), 1);

		assert_eq!(metrics.operations.submitted.Value(), 1);
	});
}

/// Compile-time reference so the test module's imported `Value` alias is used
/// even if an assertion is edited; keeps the helper types exercised.
#[allow(dead_code)]
fn _Value_Type_Anchor() -> Value { Value::Null }

use std::{
	path::PathBuf,
	sync::{
		Arc,
		atomic::{AtomicU32, Ordering},
	},
	time::Duration,
};

use Reactor::Actor::Outbox::Outbox;
use Reactor::Latest::Latest;
use Reactor::Operation::Completion::Completion;
use Reactor::Operation::Outcome::Outcome as OperationOutcome;
use Reactor::RequestSlab::RequestSlab;
use serde_json::{Value, json};
use tokio::sync::{
	Notify,
	mpsc::{UnboundedReceiver, UnboundedSender, unbounded_channel},
	oneshot,
};

use super::{
	Config::Configuration,
	Event::{CompletionEvent, Snapshot},
	Key::{FlightKey, Kind},
	Outcome::{Failure, InstallGap, Outcome, OutcomeLabel, Stage},
	Plan::InstallPlan,
	Runtime::{CancelOutcome, CancelReport, Runtime},
	Shared,
	State::{Coordinator, Flight},
	Work::{Box_Future, Commit_Handler, Prepare_Handler, Reply, Work},
};
