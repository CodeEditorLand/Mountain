//! # LibraryMountain::Environment::Language::ReactorProviders::Proactor::Runtime: bounded provider operation runtime
//!
//! ## Contract
//!
//! - `Runtime::New(Configuration)` spawns `ProviderProactor` through
//!   `Reactor::Operation::spawn_operations` and returns the handle; `Submit`
//!   validates the invocation against `Providers::Catalog::Current()`, then
//!   admits it with `Operations::try_submit_with` (never waiting for a permit).
//! - `Submit` returns `Ok(Pending)` with the generational key and an armed
//!   `OperationHandle`; `Pending::Wait` maps the settled
//!   `Reactor::Operation::Outcome` to the structured `Outcome`, and dropping an
//!   unawaited `Pending` (or the `Invoke` future) cancels the operation.
//! - `Invoke` is `Submit` followed by `Pending::Wait`, with the configured
//!   missing-provider/ext-host fallback applied to structural gaps.
//! - `Runtime::Shared()` is built once behind `OnceLock` on `Shared::Get()`;
//!   the shared runtime is entered while building so the proactor task is
//!   spawned on it.
//! - `Metrics`, `Ledger_Report`, `Completions`, `In_Flight` and `Max_In_Flight`
//!   expose the bounded accounting and event routing.
//!
//! ## Limits
//!
//! - `Submit`, `Invoke`, `Cancel` and `Cancel_All` require a Tokio runtime
//!   context on their admission paths; `Shared()` can be called from anywhere.
//! - A `Pending` dropped before `Wait` cancels the operation; the proactor
//!   still observes the `Cancelled` completion.

/// One provider operation runtime bound to its completion proactor.
pub struct Runtime {
	/// Underlying `Reactor::Operation::Operations` handle.
	operations: Operations<ProviderReply, ProviderFailure>,

	/// Shared counters, ledger, broadcast channel and surface map.
	state: Arc<State>,

	/// Bounds, attempt policy and fallback policy.
	config: Configuration,
}

/// One admitted provider operation that has not settled yet.
pub struct Pending {
	/// Generational key in the operation runtime.
	key: RequestKey,

	/// Armed operation handle; `None` only while `Wait` owns it.
	handle: Option<OperationHandle<ProviderReply, ProviderFailure>>,

	/// Shared state used to clean the surface map for non-control outcomes.
	state: Arc<State>,
}

impl Pending {
	/// The generational key for `Runtime::Cancel`.
	pub fn Key(&self) -> RequestKey { self.key }

	/// Await the operation's single settlement and map it to `Outcome`.
	pub async fn Wait(mut self) -> Outcome {
		let Some(handle) = self.handle.take() else {
			return Outcome::Failed(ProviderError::Lost);
		};

		let result = handle.wait().await;

		// Completed/failed/degraded completions carry their own surface
		// metadata, so the caller can clean the map immediately; cancelled and
		// timed-out completions need the map entry until the proactor reads it.
		if !matches!(
			&result,
			Err(OperationError::Cancelled) | Err(OperationError::TimedOut)
		) {
			self.state
				.surfaces
				.lock()
				.unwrap_or_else(Hosted::Poison::Recover::Fn)
				.remove(&self.key);
		}

		match result {
			Ok(reply) => Outcome::Delivered(reply.value),

			Err(OperationError::Failed(failure)) => {
				Outcome::Failed(failure.error)
			},

			Err(OperationError::Degraded(failure)) => {
				Outcome::Degraded(failure.error)
			},

			Err(OperationError::Cancelled) => Outcome::Cancelled,

			Err(OperationError::TimedOut) => Outcome::TimedOut,

			Err(OperationError::Lost) => Outcome::Failed(ProviderError::Lost),
		}
	}
}

impl Runtime {
	/// Build a runtime on the current Tokio runtime context.
	pub fn New(config: Configuration) -> Self {
		let state = Arc::new(State::New(&config));

		let state_for_sink = state.clone();

		let (operations, _task) = spawn_operations(
			ProviderProactor { state: state.clone() },
			config.capacity.max(1),
			config.max_in_flight.max(1),
			move |event: CompletionEvent| state_for_sink.Record_Event(&event),
		);

		Self { operations, state, config }
	}

	/// The process-wide runtime on the shared Tokio runtime.
	pub fn Shared() -> &'static Self {
		static SHARED: OnceLock<Runtime> = OnceLock::new();

		SHARED.get_or_init(|| {
			let _guard = Shared::Get().enter();

			Self::New(Configuration::default())
		})
	}

	/// Admit one provider invocation without waiting for a permit.
	///
	/// Returns `Err(Outcome::Gap(..))` for a structural gap; the invoker never
	/// runs for a rejected request.
	pub fn Submit(
		&self,

		invocation: Invocation,

		invoker: Invoker,
	) -> Result<Pending, Outcome> {
		let kind = invocation.kind;

		let method = invocation.method.clone();

		if method.is_empty() {
			return Err(self.Gap(
				Target::Kind(kind),
				&method,
				ProviderGap::InvalidRequest {
					reason: "empty invocation method".to_string(),
				},
			));
		}

		if invocation.sidecar.is_empty() {
			return Err(self.Gap(
				Target::Kind(kind),
				&method,
				ProviderGap::MissingExtHost {
					kind: Kind_Label(kind),

					method: method.clone(),

					sidecar: invocation.sidecar.clone(),
				},
			));
		}

		let Some(descriptor) = Catalog::Current().descriptor(kind) else {
			return Err(self.Gap(
				Target::Kind(kind),
				&method,
				ProviderGap::Unsupported {
					kind: Kind_Label(kind),

					reason: "provider kind is not in the derived catalog"
						.to_string(),
				},
			));
		};

		if !descriptor.has_invocation() {
			return Err(self.Gap(
				Target::Kind(kind),
				&method,
				ProviderGap::Unsupported {
					kind: Kind_Label(kind),

					reason:
						"no invocation surface was derived for the provider \
					 kind"
							.to_string(),
				},
			));
		}

		if !descriptor
			.invocation_methods
			.iter()
			.any(|candidate| *candidate == method.as_str())
		{
			return Err(self.Gap(
				Target::Kind(kind),
				&method,
				ProviderGap::UnknownInvocation {
					kind: Kind_Label(kind),

					method: method.clone(),
				},
			));
		}

		let policy = Policy::From_Config(&self.config);

		let timeout = self.config.timeout;

		let factory_invocation = invocation;

		let factory = move |_attempt: u32| {
			let invocation = factory_invocation.clone();

			let invoker = invoker.clone();

			async move {
				let kind = invocation.kind;

				let method = invocation.method.clone();

				match invoker(invocation).await {
					Ok(value) => {
						Ok(ProviderReply {
							value,

							target: Target::Kind(kind),

							method,
						})
					},

					Err(error) => {
						Err(ProviderFailure {
							error,

							target: Target::Kind(kind),

							method,
						})
					},
				}
			}
		};

		match self.operations.try_submit_with(factory, policy, Some(timeout)) {
			Ok(handle) => {
				let key = handle.key();

				self.state
					.surfaces
					.lock()
					.unwrap_or_else(Hosted::Poison::Recover::Fn)
					.insert(key, (Target::Kind(kind), method));

				Ok(Pending {
					key,

					handle: Some(handle),

					state: self.state.clone(),
				})
			},

			Err(SubmitError::Overloaded(_)) => {
				self.state.overloaded.fetch_add(1, Ordering::Relaxed);

				Err(self.Gap(
					Target::Kind(kind),
					&method,
					ProviderGap::Overloaded {
						max_in_flight: self.config.max_in_flight.max(1),
					},
				))
			},

			Err(SubmitError::Closed(_)) => {
				self.state.closed.fetch_add(1, Ordering::Relaxed);

				Err(self.Gap(Target::Kind(kind), &method, ProviderGap::Closed))
			},
		}
	}

	/// Admit one non-`ProviderType` protocol invocation without waiting for a
	/// permit.
	///
	/// Returns `Err(Outcome::Gap(..))` for a structural gap; the invoker never
	/// runs for a rejected request.
	pub fn Submit_Protocol(
		&self,

		invocation: ProtocolInvocation,

		invoker: ProtocolInvoker,
	) -> Result<Pending, Outcome> {
		self.Submit_Protocol_Within(invocation, invoker, self.config.timeout)
	}

	/// Admit one non-`ProviderType` protocol invocation with an explicit
	/// operation deadline instead of the configured default.
	///
	/// Reverse-request hooks pass a backstop above the transport call's own
	/// timeout so the existing `SendRequest`/`ForwardCancellable` timeout and
	/// cancellation path settles first with its native error shape.
	pub fn Submit_Protocol_Within(
		&self,

		invocation: ProtocolInvocation,

		invoker: ProtocolInvoker,

		timeout: Duration,
	) -> Result<Pending, Outcome> {
		let protocol = invocation.protocol.clone();

		let method = invocation.method.clone();

		let target = Target::Protocol(protocol.clone());

		if method.is_empty() {
			return Err(self.Gap(
				target,
				&method,
				ProviderGap::InvalidRequest {
					reason: "empty invocation method".to_string(),
				},
			));
		}

		if invocation.sidecar.is_empty() {
			return Err(self.Gap(
				target,
				&method,
				ProviderGap::MissingExtHost {
					kind: protocol.clone(),

					method: method.clone(),

					sidecar: invocation.sidecar.clone(),
				},
			));
		}

		let Some(descriptor) = Catalog::Current().protocol(&protocol) else {
			return Err(self.Gap(
				target,
				&method,
				ProviderGap::Unsupported {
					kind: protocol.clone(),

					reason: "protocol is not in the derived protocol catalog"
						.to_string(),
				},
			));
		};

		let Some(entry) = descriptor.method(&method) else {
			return Err(self.Gap(
				target,
				&method,
				ProviderGap::UnknownInvocation {
					kind: protocol.clone(),

					method: method.clone(),
				},
			));
		};

		// Notifications are never admitted as request/response protocol
		// invocations: only manifest-declared request methods enter the
		// proactor. `InvalidRequest` is deliberately not eligible for the
		// structural-gap fallback, so a notification can never reach the
		// request invoker through delegation either.
		if !entry.request {
			return Err(self.Gap(
				target,
				&method,
				ProviderGap::InvalidRequest {
					reason: format!(
						"protocol method {method} is a notification, not a \
						 request"
					),
				},
			));
		}

		let policy = Policy::From_Config(&self.config);

		let factory_invocation = invocation;

		let factory = move |_attempt: u32| {
			let invocation = factory_invocation.clone();

			let invoker = invoker.clone();

			async move {
				let target = Target::Protocol(invocation.protocol.clone());

				let method = invocation.method.clone();

				match invoker(invocation).await {
					Ok(value) => Ok(ProviderReply { value, target, method }),

					Err(error) => {
						Err(ProviderFailure { error, target, method })
					},
				}
			}
		};

		match self.operations.try_submit_with(factory, policy, Some(timeout)) {
			Ok(handle) => {
				let key = handle.key();

				self.state
					.surfaces
					.lock()
					.unwrap_or_else(Hosted::Poison::Recover::Fn)
					.insert(key, (target, method));

				Ok(Pending {
					key,

					handle: Some(handle),

					state: self.state.clone(),
				})
			},

			Err(SubmitError::Overloaded(_)) => {
				self.state.overloaded.fetch_add(1, Ordering::Relaxed);

				Err(self.Gap(
					target,
					&method,
					ProviderGap::Overloaded {
						max_in_flight: self.config.max_in_flight.max(1),
					},
				))
			},

			Err(SubmitError::Closed(_)) => {
				self.state.closed.fetch_add(1, Ordering::Relaxed);

				Err(self.Gap(target, &method, ProviderGap::Closed))
			},
		}
	}

	/// Submit and await one provider invocation, applying the configured
	/// structural-gap fallback policy.
	pub async fn Invoke(
		&self,

		invocation: Invocation,

		invoker: Invoker,
	) -> Outcome {
		let fallback_invocation = invocation.clone();

		let fallback_invoker = invoker.clone();

		match self.Submit(invocation, invoker) {
			Ok(pending) => pending.Wait().await,

			Err(outcome) => {
				self.Fallback(fallback_invocation, fallback_invoker, outcome)
					.await
			},
		}
	}

	/// Submit and await one non-`ProviderType` protocol invocation, applying
	/// the configured structural-gap fallback policy.
	pub async fn Invoke_Protocol(
		&self,

		invocation: ProtocolInvocation,

		invoker: ProtocolInvoker,
	) -> Outcome {
		let fallback_invocation = invocation.clone();

		let fallback_invoker = invoker.clone();

		match self.Submit_Protocol(invocation, invoker) {
			Ok(pending) => pending.Wait().await,

			Err(outcome) => {
				self.Fallback_Protocol(
					fallback_invocation,
					fallback_invoker,
					outcome,
				)
				.await
			},
		}
	}

	/// Submit and await one non-`ProviderType` protocol invocation with an
	/// explicit operation deadline, applying the configured structural-gap
	/// fallback policy.
	pub async fn Invoke_Protocol_Within(
		&self,

		invocation: ProtocolInvocation,

		invoker: ProtocolInvoker,

		timeout: Duration,
	) -> Outcome {
		let fallback_invocation = invocation.clone();

		let fallback_invoker = invoker.clone();

		match self.Submit_Protocol_Within(invocation, invoker, timeout) {
			Ok(pending) => pending.Wait().await,

			Err(outcome) => {
				self.Fallback_Protocol(
					fallback_invocation,
					fallback_invoker,
					outcome,
				)
				.await
			},
		}
	}

	/// Apply the configured fallback to a structural gap.
	async fn Fallback(
		&self,

		invocation: Invocation,

		invoker: Invoker,

		gap_outcome: Outcome,
	) -> Outcome {
		let eligible = matches!(
			&gap_outcome,

			Outcome::Gap(gap)
				if matches!(
					gap,

					ProviderGap::MissingProvider { .. }
						| ProviderGap::MissingExtHost { .. }
						| ProviderGap::Unsupported { .. }
						| ProviderGap::UnknownInvocation { .. }
				)
		);

		if !eligible || self.config.fallback == Fallback::Unavailable {
			return gap_outcome;
		}

		self.state.fallbacks.fetch_add(1, Ordering::Relaxed);

		match invoker(invocation).await {
			Ok(value) => Outcome::Delivered(value),

			Err(error) => Outcome::Failed(error),
		}
	}

	/// Apply the configured fallback to a structural protocol gap.
	async fn Fallback_Protocol(
		&self,

		invocation: ProtocolInvocation,

		invoker: ProtocolInvoker,

		gap_outcome: Outcome,
	) -> Outcome {
		let eligible = matches!(
			&gap_outcome,

			Outcome::Gap(gap)
				if matches!(
					gap,

					ProviderGap::MissingProvider { .. }
						| ProviderGap::MissingExtHost { .. }
						| ProviderGap::Unsupported { .. }
						| ProviderGap::UnknownInvocation { .. }
				)
		);

		if !eligible || self.config.fallback == Fallback::Unavailable {
			return gap_outcome;
		}

		self.state.fallbacks.fetch_add(1, Ordering::Relaxed);

		match invoker(invocation).await {
			Ok(value) => Outcome::Delivered(value),

			Err(error) => Outcome::Failed(error),
		}
	}

	/// Record a missing-provider lookup and return `Err` when the configured
	/// fallback is `Unavailable`; otherwise `Ok(())` delegates to the
	/// caller's existing lookup path.
	pub fn MissingProvider(
		&self,

		kind: ProviderType::DTOProviderType,
	) -> Result<(), Error_Common::ErrorCommon> {
		let outcome = self.ReportMissingProvider(kind);

		match self.config.fallback {
			Fallback::Unavailable => outcome.Into_Result().map(|_| ()),

			Fallback::Legacy | Fallback::Degraded => Ok(()),
		}
	}

	/// Record and return a missing-provider gap without applying fallback.
	pub fn ReportMissingProvider(
		&self,

		kind: ProviderType::DTOProviderType,
	) -> Outcome {
		self.Gap(
			Target::Kind(kind),
			"",
			ProviderGap::MissingProvider { kind: Kind_Label(kind) },
		)
	}

	/// Cancel one live operation by key.
	pub async fn Cancel(&self, key: RequestKey) -> bool {
		self.operations.cancel(key).await
	}

	/// Cancel every live operation and return how many were cancelled.
	pub async fn Cancel_All(&self) -> usize {
		self.operations.cancel_all().await
	}

	/// Current number of live operations.
	pub fn In_Flight(&self) -> usize { self.operations.in_flight() }

	/// Configured maximum number of live operations.
	pub fn Max_In_Flight(&self) -> usize { self.operations.max_in_flight() }

	/// Configuration this runtime was built with.
	pub fn Config(&self) -> &Configuration { &self.config }

	/// Point-in-time counters of this runtime.
	pub fn Metrics(&self) -> Metrics {
		Metrics {
			operations: self.operations.metrics(),

			delivered: Common::Notice::ContainerCount::New(
				self.state.delivered.load(Ordering::Relaxed),
			),

			failed: Common::Notice::ContainerCount::New(
				self.state.failed.load(Ordering::Relaxed),
			),

			degraded: Common::Notice::ContainerCount::New(
				self.state.degraded.load(Ordering::Relaxed),
			),

			gaps: Common::Notice::ContainerCount::New(
				self.state.gaps.load(Ordering::Relaxed),
			),

			timed_out: Common::Notice::ContainerCount::New(
				self.state.timed_out.load(Ordering::Relaxed),
			),

			cancelled: Common::Notice::ContainerCount::New(
				self.state.cancelled.load(Ordering::Relaxed),
			),

			overloaded: Common::Notice::ContainerCount::New(
				self.state.overloaded.load(Ordering::Relaxed),
			),

			closed: Common::Notice::ContainerCount::New(
				self.state.closed.load(Ordering::Relaxed),
			),

			fallbacks: Common::Notice::ContainerCount::New(
				self.state.fallbacks.load(Ordering::Relaxed),
			),
		}
	}

	/// Bounded routing observation report of this runtime.
	pub fn Ledger_Report(&self) -> ObservationReport {
		self.state.ledger.report()
	}

	/// Subscribe to completion events routed by the proactor.
	pub fn Completions(
		&self,
	) -> tokio::sync::broadcast::Receiver<CompletionEvent> {
		self.state.completions.subscribe()
	}

	/// Record a structural gap and return its structured outcome.
	fn Gap(&self, target: Target, method: &str, gap: ProviderGap) -> Outcome {
		self.state.Record_Gap(target, method, &gap);

		Outcome::Gap(gap)
	}
}

use std::{
	sync::{Arc, OnceLock, atomic::Ordering},
	time::Duration,
};

use Common::{
	Error::Common as Error_Common,
	LanguageFeature::DTO::ProviderType,
};
use Reactor::Capability::Fallback::Fallback;
use Reactor::Operation::OperationError::OperationError;
use Reactor::Operation::OperationHandle::OperationHandle;
use Reactor::Operation::Operations::Operations;
use Reactor::Operation::SubmitError::SubmitError;
use Reactor::RequestSlab::RequestKey;
use Reactor::Routing::ObservationReport::ObservationReport;
use Reactor::Operation::Spawn_Operations::spawn_operations;

use super::{
	Config::Configuration,
	Event::CompletionEvent,
	Invocation::{
		Invocation,
		Invoker,
		ProtocolInvocation,
		ProtocolInvoker,
		Target,
	},
	Metrics::Metrics,
	Outcome::{Kind_Label, Outcome, ProviderError, ProviderGap},
	Policy::Policy,
	Shared,
	State::{ProviderFailure, ProviderProactor, ProviderReply, State},
};
use crate::Environment::Language::ReactorProviders::Providers::Catalog::Catalog;
