//! # LibraryMountain::IPC::Cancellation::State::Eviction: bounded stale/oldest eviction under `ReactorBestEffort`
//!
//! ## Contract
//!
//! - `Evict(Registry, Count, Limit, Now) -> Report` MUST never clear the whole
//!   table. It scans the current entries, evicts every stale entry first (its
//!   cooperative token is already set, or it is older than
//!   `InflightLimit::StaleAfter` - a lost settle), and only then evicts the
//!   oldest live entries, by admission `Sequence`, until one slot is free for
//!   the new request (`Scanned >= Limit` needs `Scanned - Limit + 1` removals).
//! - Eviction MUST remove only the entries it actually took from the registry
//!   (`Registry::remove` returned `Some`), decrementing the shared count by
//!   exactly that many with a saturating compare-exchange, and MUST NOT flip
//!   any entry's `Cancelled` token: an evicted live request keeps running, it
//!   only loses its cancel binding.
//! - `Diagnostics::RecordEviction` MUST count every evicted entry as a
//!   `Hosted::Execution::BestEffort::Metrics::Metrics::dropped` outcome, increment
//!   `evicted_stale` / `evicted_live`, and append a bounded `Gap` per entry
//!   (`StaleEvicted` / `LiveEvicted`). `RecordDegraded` counts an admission
//!   that could not be registered as `degraded` with an `AdmissionDegraded`
//!   gap; `RecordReplaced` counts a replaced entry as `dropped` with an
//!   `EntryReplaced` gap; `RecordAdmitted` counts a registered admission as
//!   `delivered`.
//! - The gap ring retains at most `InflightLimit::GapCapacity` entries; older
//!   gaps are evicted oldest-first and counted in `gaps_evicted`. Detail
//!   strings are clipped to a fixed byte budget so a gap cannot retain an
//!   unbounded command, id or error.
//! - `Snapshot` MUST return an owned copy independent of the diagnostics lock;
//!   a poisoned lock is recovered, never panicked on.
//!
//! ## Limits
//!
//! - Counters are cumulative for the process lifetime and never reset.
//! - Only compiled under `ReactorBestEffort`; with the feature off `Admit`
//!   keeps the original clear-all overflow path unchanged.
//! - A stale live entry that never settles is reclaimed only after
//!   `StaleAfter`; until then, an overflowing admission may evict the oldest
//!   live entry (recorded as a `LiveEvicted` gap) so the table stays bounded.
//! - `Evict` is not a transactional snapshot of the concurrent registry: an
//!   entry removed by `Consume`/`Settle` between scan and remove is skipped and
//!   not counted as evicted.

use std::sync::atomic::{AtomicUsize, Ordering};

use super::{InflightLimit, Registry};

/// One entry removed from the in-flight table by [`Evict`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub(in crate::IPC::Cancellation) struct Evicted {
	/// Correlation id of the evicted entry.
	pub CorrelationID: String,

	/// Command the evicted request was dispatching.
	pub Command: String,

	/// Session channel the evicted id belonged to.
	pub Channel: String,

	/// Monotonic admission order assigned when it was registered.
	pub Sequence: u64,

	/// Age of the entry at eviction, in milliseconds.
	pub AgeMillis: u64,
}

/// What one [`Evict`] call scanned and removed.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(in crate::IPC::Cancellation) struct Report {
	/// Entries present in the registry when the scan ran.
	pub Scanned: usize,

	/// Entries that had to be removed to leave a slot for the new request.
	pub Need: usize,

	/// Stale entries removed (cancelled token or older than `StaleAfter`).
	pub StaleEvicted: Vec<Evicted>,

	/// Oldest live entries removed after the stale entries.
	pub LiveEvicted: Vec<Evicted>,
}

impl Report {
	/// Total entries actually removed from the registry.
	pub(in crate::IPC::Cancellation) fn Removed(&self) -> usize {
		self.StaleEvicted.len() + self.LiveEvicted.len()
	}
}

/// One scanned in-flight entry, classified for eviction.
#[derive(Debug, Clone)]
struct Candidate {
	Key: String,

	Command: String,

	Channel: String,

	Sequence: u64,

	AdmittedAt: u64,

	Stale: bool,
}

/// Remove stale entries first, then the oldest live entries, only as many as
/// needed to leave room for one new admission at `Limit`.
pub(in crate::IPC::Cancellation) fn Evict(
	Registry: &Registry::StateRegistryType,

	Count: &AtomicUsize,

	Limit: usize,

	Now: u64,
) -> Report {
	let mut Candidates: Vec<Candidate> = Vec::new();

	let _ = Registry.scan::<String, ()>(.., |Key, Entry| {
		let Cancelled = Entry.Cancelled.Is_Cancelled();

		let Age = Now.saturating_sub(Entry.AdmittedAt);

		Candidates.push(Candidate {
			Key: Key.clone(),

			Command: Entry.Command.clone(),

			Channel: Entry.Channel.clone(),

			Sequence: Entry.Sequence,

			AdmittedAt: Entry.AdmittedAt,

			Stale: Cancelled
				|| Age >= InflightLimit::StaleAfter.as_millis() as u64,
		});

		std::ops::ControlFlow::Continue(())
	});

	let Scanned = Candidates.len();

	let Need = if Scanned >= Limit { Scanned - Limit + 1 } else { 0 };

	let mut Report = Report {
		Scanned,

		Need,

		StaleEvicted: Vec::new(),

		LiveEvicted: Vec::new(),
	};

	if Need == 0 {
		return Report;
	}

	let mut Stale: Vec<Candidate> =
		Candidates.iter().filter(|Each| Each.Stale).cloned().collect();

	Stale.sort_by_key(|Each| (Each.Sequence, Each.AdmittedAt));

	let mut Live: Vec<Candidate> =
		Candidates.into_iter().filter(|Each| !Each.Stale).collect();

	Live.sort_by_key(|Each| (Each.Sequence, Each.AdmittedAt));

	// Reclaim every stale entry: they are cancelled or lost settles, so
	// removing them frees room without touching a live request.
	for Each in Stale {
		if let Some(Removed) = RemoveOne(Registry, Count, Each, Now) {
			Report.StaleEvicted.push(Removed);
		}
	}

	let RemainingNeed = Need.saturating_sub(Report.StaleEvicted.len());

	// Still full of live entries: evict only the oldest ones needed for the
	// new admission, never the whole table.
	for Each in Live.into_iter().take(RemainingNeed) {
		if let Some(Removed) = RemoveOne(Registry, Count, Each, Now) {
			Report.LiveEvicted.push(Removed);
		}
	}

	Report
}

/// Remove one candidate if it is still present; decrement the shared count by
/// one only when this call actually removed it.
fn RemoveOne(
	Registry: &Registry::StateRegistryType,

	Count: &AtomicUsize,

	Candidate: Candidate,

	Now: u64,
) -> Option<Evicted> {
	Registry.remove(&Candidate.Key)?;

	let _ = Count.try_update(Ordering::AcqRel, Ordering::Acquire, |N| {
		Some(N.saturating_sub(1))
	});

	let AgeMillis = Now.saturating_sub(Candidate.AdmittedAt);

	Some(Evicted {
		CorrelationID: Candidate.Key,

		Command: Candidate.Command,

		Channel: Candidate.Channel,

		Sequence: Candidate.Sequence,

		AgeMillis,
	})
}

/// Counters and bounded gaps for the cancellation table under
/// `ReactorBestEffort`.
pub mod Diagnostics {
	use std::sync::{Mutex, MutexGuard, OnceLock};

	use ::Hosted::Execution::BestEffort::{Metrics::Metrics, Outcome::Outcome};
	use ::Reactor::Ring::Ring;

	use super::{Evicted, Report};

	/// Maximum gap entries retained by the bounded ring.
	pub const GAP_CAPACITY: usize = super::super::InflightLimit::GapCapacity;

	/// Maximum bytes retained for one clipped text field.
	pub const TEXT_LIMIT: usize = 160;

	/// Why a cancellation-table gap was recorded.
	#[derive(Debug, Clone, Copy, PartialEq, Eq)]
	pub enum GapKind {
		/// A cancelled or aged entry was reclaimed at the ceiling.
		StaleEvicted,

		/// The oldest live entry lost its cancel binding at the ceiling.
		LiveEvicted,

		/// The request was admitted without an in-flight entry.
		AdmissionDegraded,

		/// A duplicate correlation id replaced an existing in-flight entry.
		EntryReplaced,
	}

	impl GapKind {
		/// The lowercase label of this gap kind.
		pub const fn as_str(self) -> &'static str {
			match self {
				Self::StaleEvicted => "stale-evicted",

				Self::LiveEvicted => "live-evicted",

				Self::AdmissionDegraded => "admission-degraded",

				Self::EntryReplaced => "entry-replaced",
			}
		}
	}

	impl std::fmt::Display for GapKind {
		fn fmt(
			&self,

			Formatter: &mut std::fmt::Formatter<'_>,
		) -> std::fmt::Result {
			Formatter.write_str(self.as_str())
		}
	}

	/// One bounded loss record for the cancellation table.
	#[derive(Debug, Clone, PartialEq, Eq)]
	pub struct Gap {
		/// Why the gap was recorded.
		pub kind: GapKind,

		/// Correlation id involved.
		pub correlation_id: String,

		/// Command the request was dispatching.
		pub command: String,

		/// Session channel derived from the correlation id.
		pub channel: String,

		/// Human-readable detail.
		pub detail: String,

		/// Monotonic per-process gap sequence.
		pub sequence: u64,
	}

	/// Owned diagnostic snapshot of the cancellation table.
	#[derive(Debug, Clone, Default, PartialEq, Eq)]
	pub struct Snapshot {
		/// Typed outcome counters (`delivered` admissions, `dropped`
		/// evictions, `degraded` unregistered admissions).
		pub metrics: Metrics,

		/// Stale entries evicted at the ceiling.
		pub evicted_stale: u64,

		/// Oldest live entries evicted at the ceiling.
		pub evicted_live: u64,

		/// Gap entries evicted from the bounded ring.
		pub gaps_evicted: u64,

		/// Retained gap entries, oldest-first.
		pub last_gaps: Vec<Gap>,
	}

	/// Locked counters, per-kind eviction totals and the bounded gap ring.
	struct State {
		metrics: Metrics,

		evicted_stale: u64,

		evicted_live: u64,

		gaps: Ring<Gap>,

		gap_sequence: u64,
	}

	/// Process-wide or locally owned cancellation diagnostics.
	pub struct Recorder {
		state: Mutex<State>,
	}

	impl Recorder {
		/// Build empty diagnostics with the default bounded gap ring.
		pub fn New() -> Self {
			Self {
				state: Mutex::new(State {
					metrics: Metrics::new(),

					evicted_stale: 0,

					evicted_live: 0,

					gaps: Ring::new(GAP_CAPACITY),

					gap_sequence: 0,
				}),
			}
		}

		/// The process-wide diagnostics shared by every `Admit` call.
		pub fn Shared() -> &'static Self {
			static SHARED: OnceLock<Recorder> = OnceLock::new();

			SHARED.get_or_init(Self::New)
		}

		/// Lock the state, recovering from a poisoned mutex without panicking.
		fn Lock(&self) -> MutexGuard<'_, State> {
			match self.state.lock() {
				Ok(Guard) => Guard,

				Err(Poisoned) => Poisoned.into_inner(),
			}
		}

		/// Append one bounded gap, clipping its text fields.
		fn PushGap(
			State: &mut State,

			Kind: GapKind,

			CorrelationID: &str,

			Command: &str,

			Channel: &str,

			Detail: &str,
		) {
			State.gap_sequence = State.gap_sequence.saturating_add(1);

			let Sequence = State.gap_sequence;

			let _ = State.gaps.push(Gap {
				kind: Kind,

				correlation_id: Clip(CorrelationID, TEXT_LIMIT),

				command: Clip(Command, TEXT_LIMIT),

				channel: Clip(Channel, TEXT_LIMIT),

				detail: Clip(Detail, TEXT_LIMIT),

				sequence: Sequence,
			});
		}

		/// Count a correlated request that received a token and in-flight
		/// entry.
		pub fn RecordAdmitted(&self) {
			let mut State = self.Lock();

			State.metrics.record(&Outcome::Delivered { value: () });
		}

		/// Count every entry an [`super::Evict`] call actually removed and
		/// record one gap per entry.
		pub fn RecordEviction(&self, Report: &Report) {
			let mut State = self.Lock();

			for Each in &Report.StaleEvicted {
				State.evicted_stale = State.evicted_stale.saturating_add(1);

				State.metrics.record(&Outcome::<()>::Dropped {
					reason: "stale in-flight entry evicted at capacity"
						.to_string(),
				});

				Self::PushGap(
					&mut State,
					GapKind::StaleEvicted,
					&Each.CorrelationID,
					&Each.Command,
					&Each.Channel,
					&StaleDetail(Each),
				);
			}

			for Each in &Report.LiveEvicted {
				State.evicted_live = State.evicted_live.saturating_add(1);

				State.metrics.record(&Outcome::<()>::Dropped {
					reason: "oldest live in-flight entry evicted at capacity"
						.to_string(),
				});

				Self::PushGap(
					&mut State,
					GapKind::LiveEvicted,
					&Each.CorrelationID,
					&Each.Command,
					&Each.Channel,
					&LiveDetail(Each),
				);
			}
		}

		/// Count a request admitted without an in-flight entry because the
		/// registry insert failed; the request proceeds uncancellable.
		pub fn RecordDegraded(
			&self,

			CorrelationID: &str,

			Command: &str,

			Channel: &str,

			Detail: &str,
		) {
			let mut State = self.Lock();

			State.metrics.record(&Outcome::Degraded {
				value: (),

				fallback: "admitted without cancel binding".to_string(),
			});

			Self::PushGap(
				&mut State,
				GapKind::AdmissionDegraded,
				CorrelationID,
				Command,
				Channel,
				Detail,
			);
		}

		/// Count a duplicate correlation id that replaced an existing entry;
		/// the replaced request loses its cancel binding.
		pub fn RecordReplaced(
			&self,

			CorrelationID: &str,

			Command: &str,

			Channel: &str,

			ReplacedCommand: &str,
		) {
			let mut State = self.Lock();

			State.metrics.record(&Outcome::<()>::Dropped {
				reason: "duplicate correlation id replaced in-flight entry"
					.to_string(),
			});

			Self::PushGap(
				&mut State,
				GapKind::EntryReplaced,
				CorrelationID,
				Command,
				Channel,
				&format!(
					"duplicate correlation id replaced in-flight command '{}'; \
					 the prior request lost its cancel binding",
					Clip(ReplacedCommand, TEXT_LIMIT)
				),
			);
		}

		/// Take an owned snapshot of counters and retained gaps.
		pub fn Snapshot(&self) -> Snapshot {
			let State = self.Lock();

			Snapshot {
				metrics: State.metrics,

				evicted_stale: State.evicted_stale,

				evicted_live: State.evicted_live,

				gaps_evicted: State.gaps.dropped(),

				last_gaps: State.gaps.iter().cloned().collect(),
			}
		}
	}

	impl Default for Recorder {
		fn default() -> Self { Self::New() }
	}

	/// Build empty cancellation diagnostics with the default bounded ring.
	pub fn New() -> Recorder { Recorder::New() }

	/// The process-wide cancellation diagnostics shared by every `Admit` call.
	pub fn Shared() -> &'static Recorder { Recorder::Shared() }

	/// Take an owned snapshot of the process-wide cancellation diagnostics.
	pub fn Snapshot() -> Snapshot { Shared().Snapshot() }

	/// Detail text for a stale eviction.
	fn StaleDetail(Each: &Evicted) -> String {
		format!(
			"stale in-flight entry evicted at capacity (sequence={}, age_ms={})",
			Each.Sequence, Each.AgeMillis
		)
	}

	/// Detail text for a live eviction.
	fn LiveDetail(Each: &Evicted) -> String {
		format!(
			"oldest live in-flight entry evicted at capacity (sequence={}, \
			 age_ms={}); request continues without cancel binding",
			Each.Sequence, Each.AgeMillis
		)
	}

	/// Clip `Value` to at most `Limit` bytes on a character boundary, appending
	/// an ellipsis when truncated.
	fn Clip(Value: &str, Limit: usize) -> String {
		if Value.len() <= Limit {
			return Value.to_string();
		}

		let mut End = Limit;

		while End > 0 && !Value.is_char_boundary(End) {
			End -= 1;
		}

		format!("{}…", &Value[..End])
	}
}

#[cfg(test)]
mod Test {
	use std::{
		sync::{
			Arc,
			Mutex,
			atomic::{AtomicUsize, Ordering},
		},
		time::Duration,
	};

	use bbtree::BBTreeMap;
	use Hosted::Time::Scope::Scope as Cancellation;

	use super::{
		super::{InFlight, InflightLimit, Registry, Target},
		Diagnostics as DiagnosticsModule,
		Evict,
	};

	fn Entry(
		Command: &str,

		Cancelled: bool,

		AdmittedAt: u64,

		Sequence: u64,
	) -> InFlight::StateInFlight {
		InFlight::StateInFlight {
			Command: Command.to_string(),

			Channel: "wind".to_string(),

			Cancelled: Token(Cancelled),

			Bound: Arc::new(Mutex::new(Target::Enum::Unbound)),

			Sequence,

			AdmittedAt,
		}
	}

	/// One cooperative token, cancelled when `Cancelled` is true.
	fn Token(Cancelled: bool) -> Cancellation {
		let Token = Cancellation::New();

		if Cancelled {
			let _ = Token.Cancel();
		}

		Token
	}

	/// Stale entries (a set token or an age beyond `StaleAfter`) are reclaimed
	/// first; every live entry stays in the table with its token untouched and
	/// its count preserved.
	#[test]
	fn stale_entries_are_evicted_first_and_live_tokens_are_preserved() {
		let Now = Hosted::Time::Now_Millis::Fn();

		let Old = Now.saturating_sub(
			(InflightLimit::StaleAfter + Duration::from_secs(1)).as_millis()
				as u64,
		);

		let Registry: Registry::StateRegistryType = Arc::new(BBTreeMap::new());

		let Count = Arc::new(AtomicUsize::new(0));

		let Entries = [
			("wind-stale-cancelled", Entry("search", true, Now, 1)),
			("wind-stale-aged", Entry("git", false, Old, 2)),
			("wind-live-1", Entry("file", false, Now, 3)),
			("wind-live-2", Entry("file", false, Now, 4)),
			("wind-live-3", Entry("file", false, Now, 5)),
		];

		for (Key, Value) in Entries {
			assert!(Registry.insert(Key.to_string(), Value).is_ok());
		}

		Count.store(5, Ordering::SeqCst);

		let Report = Evict(&Registry, &Count, 5, Now);

		assert_eq!(Report.Scanned, 5);

		assert_eq!(Report.Need, 1);

		assert_eq!(Report.StaleEvicted.len(), 2);

		assert_eq!(Report.LiveEvicted.len(), 0);

		for Key in ["wind-stale-cancelled", "wind-stale-aged"] {
			assert!(
				!Registry.contains_key(Key),
				"stale entry {Key} must be reclaimed"
			);
		}

		for Key in ["wind-live-1", "wind-live-2", "wind-live-3"] {
			assert!(
				!Registry
					.read(Key, |_, Each| Each.Cancelled.clone())
					.expect("live entry must stay registered")
					.Is_Cancelled(),
				"eviction must not cancel live token for {Key}"
			);
		}

		assert_eq!(
			Count.load(Ordering::SeqCst),
			3,
			"count must drop by exactly the two removed entries"
		);

		let Recorder = DiagnosticsModule::New();

		Recorder.RecordEviction(&Report);

		let Snapshot = Recorder.Snapshot();

		assert_eq!(Snapshot.metrics.dropped, 2);

		assert_eq!(Snapshot.evicted_stale, 2);

		assert_eq!(Snapshot.evicted_live, 0);

		assert_eq!(Snapshot.last_gaps.len(), 2);

		assert!(Snapshot.last_gaps.iter().all(|Gap| {
			Gap.kind == DiagnosticsModule::GapKind::StaleEvicted
		}));
	}

	/// With no stale entries, only the oldest live entries needed for one new
	/// slot are evicted; newer live tokens survive, the evicted token is not
	/// flipped, and the eviction is counted with a `LiveEvicted` gap.
	#[test]
	fn oldest_live_entry_is_evicted_only_when_no_stale_and_counted() {
		let Now = Hosted::Time::Now_Millis::Fn();

		let Registry: Registry::StateRegistryType = Arc::new(BBTreeMap::new());

		let Count = Arc::new(AtomicUsize::new(0));

		let OldestToken = Cancellation::New();

		assert!(
			Registry
				.insert(
					"wind-oldest".to_string(),
					(|Command: &str, Token: Cancellation, Sequence: u64| {
						InFlight::StateInFlight {
							Command: Command.to_string(),

							Channel: "wind".to_string(),

							Cancelled: Token,

							Bound: Arc::new(Mutex::new(Target::Enum::Unbound)),

							Sequence,

							AdmittedAt: Now,
						}
					})("workbench", OldestToken.clone(), 1),
				)
				.is_ok()
		);

		for Sequence in [2u64, 3u64] {
			assert!(
				Registry
					.insert(
						format!("wind-live-{Sequence}"),
						Entry("file", false, Now, Sequence),
					)
					.is_ok()
			);
		}

		Count.store(3, Ordering::SeqCst);

		let Report = Evict(&Registry, &Count, 3, Now);

		assert_eq!(Report.Need, 1);

		assert_eq!(Report.StaleEvicted.len(), 0);

		assert_eq!(Report.LiveEvicted.len(), 1);

		assert_eq!(Report.LiveEvicted[0].CorrelationID, "wind-oldest");

		assert_eq!(Report.Removed(), 1);

		assert!(!Registry.contains_key("wind-oldest"));

		assert!(!OldestToken.Is_Cancelled());

		for Sequence in [2u64, 3u64] {
			let Key = format!("wind-live-{Sequence}");

			assert!(Registry.contains_key(&Key));

			assert!(
				!Registry
					.read(&Key, |_, Each| Each.Cancelled.clone())
					.expect("newer live entry stays registered")
					.Is_Cancelled()
			);
		}

		assert_eq!(Count.load(Ordering::SeqCst), 2);

		// The new admission fills the freed slot and the count returns to the
		// ceiling exactly.
		assert!(
			Registry
				.insert("wind-new".to_string(), Entry("file", false, Now, 4))
				.is_ok()
		);

		Count.fetch_add(1, Ordering::SeqCst);

		assert_eq!(Count.load(Ordering::SeqCst), 3);

		let Recorder = DiagnosticsModule::New();

		Recorder.RecordEviction(&Report);

		let Snapshot = Recorder.Snapshot();

		assert_eq!(Snapshot.metrics.dropped, 1);

		assert_eq!(Snapshot.evicted_live, 1);

		assert_eq!(Snapshot.last_gaps.len(), 1);

		assert_eq!(
			Snapshot.last_gaps[0].kind,
			DiagnosticsModule::GapKind::LiveEvicted
		);

		assert_eq!(Snapshot.last_gaps[0].correlation_id, "wind-oldest");

		assert!(
			Snapshot.last_gaps[0].detail.contains("without cancel binding")
		);
	}

	/// The gap ring stays bounded, evictions of gaps are counted, and degraded
	/// or replaced admissions are explicit outcomes rather than silence.
	#[test]
	fn gap_ring_is_bounded_and_degraded_admissions_are_recorded() {
		let Recorder = DiagnosticsModule::New();

		Recorder.RecordDegraded(
			"wind-degraded",
			"file",
			"wind",
			"in-flight table insert failed",
		);

		let Extra = 10u64;

		for Index in 0..(InflightLimit::GapCapacity as u64 + Extra) {
			Recorder.RecordReplaced(
				&format!("wind-dup-{Index}"),
				"file",
				"wind",
				"file",
			);
		}

		let Snapshot = Recorder.Snapshot();

		assert_eq!(Snapshot.metrics.degraded, 1);

		assert_eq!(
			Snapshot.metrics.dropped,
			InflightLimit::GapCapacity as u64 + Extra
		);

		assert_eq!(Snapshot.last_gaps.len(), InflightLimit::GapCapacity);

		assert_eq!(Snapshot.gaps_evicted, Extra + 1);

		assert_eq!(
			Recorder.Snapshot().last_gaps.len(),
			Snapshot.last_gaps.len()
		);
	}

	/// The diagnostics of two recorders are independent; the process-wide one
	/// is reachable through `Snapshot`.
	#[test]
	fn local_diagnostics_are_independent_of_the_process_snapshot() {
		let First = DiagnosticsModule::New();

		let Second = DiagnosticsModule::New();

		First.RecordAdmitted();

		First.RecordDegraded("wind-a", "file", "wind", "insert failed");

		assert_eq!(First.Snapshot().metrics.delivered, 1);

		assert_eq!(First.Snapshot().metrics.degraded, 1);

		assert!(Second.Snapshot().metrics.is_empty());

		assert!(Second.Snapshot().last_gaps.is_empty());

		assert_eq!(
			DiagnosticsModule::Snapshot(),
			DiagnosticsModule::Shared().Snapshot()
		);
	}
}