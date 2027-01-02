//! # LibraryMountain::IPC::ReactorCoverage::Dispatch::Fallback: classify and dispatch one fallback command
//!
//! ## Contract
//!
//! - `Fn(command, arguments, runtime, handle)` MUST classify `command` through
//!   `Plan::Current::Fn()` with `Shape::Flags::Fn(command)` and return
//!   `Option<Result<Value, String>>`:
//!   - `Native` -> `None`;
//!   - `Alias(target)` -> `Some(Alias::Fn(...).await)`;
//!   - `Delegate` -> `Some(Delegate::Fn(...).await)`;
//!   - `DiscardAck` ->
//!     `Some(Discard::Ack::Fn(Reason::New("Coverage:DiscardAck")))`;
//!   - `Generic` or `Unavailable` -> `Some(Unavailable::Fn(...))`.
//! - `None` MUST mean the caller keeps its existing fallback logic; `Some`
//!   carries the complete `Result<Value, String>`.
//! - With `ReactorObservation` enabled, a handled fallback outcome is recorded
//!   once through `ReactorObservation::Record::Fallback` (or
//!   `Record::FallbackOpen` for a circuit-open gap) and the active
//!   per-invocation token is marked through `Invocation::Mark`, so the
//!   dispatcher can hand the wrapper's `Record::Invoke` a receipt and no second
//!   native observation is added for the same call.
//!
//! ## Limits
//!
//! - The runtime and application handle are accepted for signature stability
//!   with the dispatcher call site but are not used by the current routes.
//! - Without `ReactorObservation`, handled outcomes are recorded only by
//!   `ReactorParity::Runtime::Observe`/`ObserveOpen` when `ReactorParity` is
//!   enabled.

/// Classify one fallback command and return its covered outcome, or `None` to
/// keep the existing fallback logic.
pub async fn Fn(
	command: &str,

	Arguments: &[Value],

	_RunTime: &Arc<ApplicationRunTime>,

	_ApplicationHandle: &AppHandle,
) -> Option<Result<Value, String>> {
	let flags = Shape::Flags::Fn(command);

	let plan = Plan::Current::Fn();

	let classification = plan.classify(command, flags);

	let decision = classification.decision();

	#[cfg(feature = "ReactorParity")]
	if !flags.contains(Flags::NOTIFICATION)
		&& crate::IPC::ReactorParity::Runtime::CircuitOpen(decision)
	{
		crate::IPC::ReactorCoverage::Gap::Ring::Fn().record(
			command,
			decision,
			"Coverage:CircuitOpen",
		);

		#[cfg(feature = "ReactorObservation")]
		{
			crate::IPC::ReactorObservation::Record::FallbackOpen(
				command, decision,
			);

			crate::IPC::ReactorObservation::Invocation::Mark(command);
		}

		#[cfg(not(feature = "ReactorObservation"))]
		crate::IPC::ReactorParity::Runtime::ObserveOpen(command, decision);

		return Some(Err(format!(
			"IPC coverage circuit open: method='{}' route={} implementation='{}'",
			command,
			decision.as_str(),
			decision.required_implementation().unwrap_or("discard")
		)));
	}

	let outcome = match decision {
		Decision::Native => None,

		Decision::Alias(target) => {
			Some(super::Alias::Fn(command, target, Arguments, flags).await)
		},

		Decision::Delegate => {
			Some(super::Delegate::Fn(command, Arguments, flags).await)
		},

		Decision::DiscardAck => {
			Some(Discard::Ack::Fn(Reason::New("Coverage:DiscardAck")))
		},

		Decision::Generic | Decision::Unavailable => {
			Some(super::Unavailable::Fn(command, &classification, flags))
		},
	};

	#[cfg(feature = "ReactorObservation")]
	if let Some(result) = &outcome {
		crate::IPC::ReactorObservation::Record::Fallback(
			command,
			decision,
			flags.contains(Flags::NOTIFICATION),
			result.is_ok(),
		);

		crate::IPC::ReactorObservation::Invocation::Mark(command);
	}

	#[cfg(all(not(feature = "ReactorObservation"), feature = "ReactorParity"))]
	if let Some(result) = &outcome {
		crate::IPC::ReactorParity::Runtime::Observe(
			command,
			decision,
			flags.contains(Flags::NOTIFICATION),
			result.is_ok(),
		);
	}

	outcome
}

use std::sync::Arc;

use serde_json::Value;
use tauri::AppHandle;
use Reactor::Coverage::Decision::Decision;
use Reactor::Coverage::Flags::Flags;
use Store::Foundation::Discard::{self, Reason::DiscardReasonRow as Reason};

use crate::{
	IPC::ReactorCoverage::{Plan, Shape},
	RunTime::ApplicationRunTime::RunTimeApplicationRunTime as ApplicationRunTime,
};
