//! # LibraryMountain::Environment::Language::ReactorProviders::Proactor::State: shared proactor state and sink
//!
//! ## Contract
//!
//! - `ProviderProactor::completed` maps each `Reactor::Operation::Completion`
//!   into one `CompletionEvent` and pushes it to the outbox; `Delivered`,
//!   `Failed` and `Degraded` carry their own kind/method metadata, while
//!   `Cancelled`/`TimedOut` look the surface up in the shared surface map.
//! - `State::Record_Event` increments the matching atomic counter, records one
//!   `Reactor::Routing::Observation` in the bounded ledger and broadcasts the
//!   event in settlement order.
//! - `State::Record_Gap` records a pre-admission gap with no request key and
//!   broadcasts it through the same path.
//!
//! ## Limits
//!
//! - A cancelled/timed-out operation whose surface map entry was not yet
//!   visible is recorded as method `"unknown"` with no kind.
//! - Broadcast receivers that fall behind observe `Lagged`; the counters and
//!   ledger remain cumulative.

use std::sync::{
	Mutex,
	atomic::{AtomicU64, Ordering},
};

use bbtree::unsync::BBTreeMap;
use Common::LanguageFeature::DTO::ProviderType;
use Reactor::Actor::Outbox::Outbox;
use Reactor::Actor::Proactor::Proactor;
use Reactor::Operation::Completion::Completion;
use Reactor::Operation::Outcome::Outcome as OperationOutcome;
use Reactor::RequestSlab::RequestKey;
use Reactor::Routing::Fidelity::Fidelity;
use Reactor::Routing::Ledger::Ledger;
use Reactor::Routing::Observation::Observation;
use Reactor::Routing::ResultKind::ResultKind;
use Reactor::Routing::Route::Route;
use serde_json::Value;
use tokio::sync::broadcast;

use super::{
	Config::Configuration,
	Event::CompletionEvent,
	Invocation::Target,
	Outcome::{Outcome, ProviderError},
};

/// Successful operation payload carrying the surface metadata needed by the
/// completion proactor.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct ProviderReply {
	/// Delivered provider value.
	pub value: Value,

	/// Surface invoked (provider kind or protocol key).
	pub target: Target,

	/// Invocation method.
	pub method: String,
}

/// Failed/degraded operation payload carrying the surface metadata.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct ProviderFailure {
	/// Final provider error.
	pub error: ProviderError,

	/// Surface invoked (provider kind or protocol key).
	pub target: Target,

	/// Invocation method.
	pub method: String,
}

/// Shared counters, ledger, completion channel and surface map.
pub(crate) struct State {
	/// Settlements with `Outcome::Delivered`.
	pub delivered: AtomicU64,

	/// Settlements with `Outcome::Failed`.
	pub failed: AtomicU64,

	/// Settlements with `Outcome::Degraded`.
	pub degraded: AtomicU64,

	/// Gaps recorded (pre-admission and settled).
	pub gaps: AtomicU64,

	/// Settlements with `Outcome::TimedOut`.
	pub timed_out: AtomicU64,

	/// Settlements with `Outcome::Cancelled`.
	pub cancelled: AtomicU64,

	/// Admissions refused as overloaded.
	pub overloaded: AtomicU64,

	/// Admissions refused because the mailbox was closed.
	pub closed: AtomicU64,

	/// Structural gaps delegated to the existing provider path.
	pub fallbacks: AtomicU64,

	/// Bounded routing observation ledger.
	pub ledger: Ledger,

	/// Completion event broadcast channel.
	pub completions: broadcast::Sender<CompletionEvent>,

	/// Live operation surface map keyed by generational request key.
	pub surfaces: Mutex<BBTreeMap<RequestKey, (Target, String)>>,
}

impl State {
	/// Build zeroed state with bounded ledger and completion channel.
	pub(crate) fn New(config: &Configuration) -> Self {
		let (completions, _) =
			broadcast::channel(config.completion_capacity.max(1));

		Self {
			delivered: AtomicU64::new(0),

			failed: AtomicU64::new(0),

			degraded: AtomicU64::new(0),

			gaps: AtomicU64::new(0),

			timed_out: AtomicU64::new(0),

			cancelled: AtomicU64::new(0),

			overloaded: AtomicU64::new(0),

			closed: AtomicU64::new(0),

			fallbacks: AtomicU64::new(0),

			ledger: Ledger::new(config.ledger_capacity.max(1)),

			completions,

			surfaces: Mutex::new(BBTreeMap::new()),
		}
	}

	/// Surface `(kind, method)` registered for `key`, when present.
	pub(crate) fn Surface_Of(
		&self,

		key: RequestKey,
	) -> Option<(Target, String)> {
		self.surfaces
			.lock()
			.unwrap_or_else(Hosted::Poison::Recover::Fn)
			.get(&key)
			.cloned()
	}

	/// Record one completion event: counters, ledger and broadcast.
	pub(crate) fn Record_Event(&self, event: &CompletionEvent) {
		let result = match &event.outcome {
			Outcome::Delivered(_) => {
				self.delivered.fetch_add(1, Ordering::Relaxed);

				ResultKind::Delivered
			},

			Outcome::Failed(_) => {
				self.failed.fetch_add(1, Ordering::Relaxed);

				ResultKind::Failed
			},

			Outcome::Degraded(_) => {
				self.degraded.fetch_add(1, Ordering::Relaxed);

				ResultKind::Degraded
			},

			Outcome::Gap(_) => {
				self.gaps.fetch_add(1, Ordering::Relaxed);

				ResultKind::Gap
			},

			Outcome::TimedOut => {
				self.timed_out.fetch_add(1, Ordering::Relaxed);

				ResultKind::Failed
			},

			Outcome::Cancelled => {
				self.cancelled.fetch_add(1, Ordering::Relaxed);

				ResultKind::Failed
			},
		};

		self.ledger.record(&Observation::new(
			match event.method.is_empty() {
				true => "unknown".to_string(),

				false => event.method.clone(),
			},
			Route::Native,
			"reactor-providers:proactor",
			Fidelity::Unverified,
			result,
		));

		let _ = self.completions.send(event.clone());
	}

	/// Record a pre-admission structural gap.
	pub(crate) fn Record_Gap(
		&self,

		target: Target,

		method: &str,

		gap: &super::Outcome::ProviderGap,
	) {
		let (kind, protocol) = Event_Target(&target);

		self.Record_Event(&CompletionEvent {
			key: None,

			kind,

			protocol,

			method: method.to_string(),

			outcome: Outcome::Gap(gap.clone()),
		});
	}
}

/// Completion-driven provider proactor state machine.
pub(crate) struct ProviderProactor {
	/// Shared state used to resolve cancelled/timed-out surfaces.
	pub state: std::sync::Arc<State>,
}

impl Proactor for ProviderProactor {
	type Completion = Completion<ProviderReply, ProviderFailure>;

	type Event = CompletionEvent;

	fn completed(
		&mut self,

		completion: Completion<ProviderReply, ProviderFailure>,

		out: &mut Outbox<CompletionEvent>,
	) {
		let key = completion.key;

		let event = match completion.outcome {
			OperationOutcome::Completed(reply) => {
				let (kind, protocol) = Event_Target(&reply.target);

				CompletionEvent {
					key: Some(key),

					kind,

					protocol,

					method: reply.method,

					outcome: Outcome::Delivered(reply.value),
				}
			},

			OperationOutcome::Failed(failure) => {
				let (kind, protocol) = Event_Target(&failure.target);

				CompletionEvent {
					key: Some(key),

					kind,

					protocol,

					method: failure.method,

					outcome: Outcome::Failed(failure.error),
				}
			},

			OperationOutcome::Degraded(failure) => {
				let (kind, protocol) = Event_Target(&failure.target);

				CompletionEvent {
					key: Some(key),

					kind,

					protocol,

					method: failure.method,

					outcome: Outcome::Degraded(failure.error),
				}
			},

			OperationOutcome::Cancelled => {
				let surface = self.state.Surface_Of(key);

				let (kind, protocol) = surface
					.as_ref()
					.map(|(target, _)| Event_Target(target))
					.unwrap_or((None, None));

				CompletionEvent {
					key: Some(key),

					kind,

					protocol,

					method: surface
						.map(|(_, method)| method)
						.unwrap_or_else(|| "unknown".to_string()),

					outcome: Outcome::Cancelled,
				}
			},

			OperationOutcome::TimedOut => {
				let surface = self.state.Surface_Of(key);

				let (kind, protocol) = surface
					.as_ref()
					.map(|(target, _)| Event_Target(target))
					.unwrap_or((None, None));

				CompletionEvent {
					key: Some(key),

					kind,

					protocol,

					method: surface
						.map(|(_, method)| method)
						.unwrap_or_else(|| "unknown".to_string()),

					outcome: Outcome::TimedOut,
				}
			},
		};

		// The proactor owns cleanup so a cancellation/timeout lookup cannot
		// race with the caller waking from the reply.
		self.state
			.surfaces
			.lock()
			.unwrap_or_else(Hosted::Poison::Recover::Fn)
			.remove(&key);

		out.push(event);
	}
}

/// Event target fields for one surface: provider kind or protocol key.
fn Event_Target(
	target: &Target,
) -> (Option<ProviderType::DTOProviderType>, Option<String>) {
	match target {
		Target::Kind(kind) => (Some(*kind), None),

		Target::Protocol(protocol) => (None, Some(protocol.clone())),
	}
}