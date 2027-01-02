//! # LibraryMountain::Environment::Language::ReactorProviders::Proactor::Outcome: structured provider outcomes and errors
//!
//! ## Contract
//!
//! - `Outcome` is the closed structured outcome vocabulary: `Delivered(Value)`,
//!   `Failed(ProviderError)`, `Degraded(ProviderError)`, `Gap(ProviderGap)`,
//!   `TimedOut` and `Cancelled`.
//! - `ProviderError` carries the final failure of an actual invocation;
//!   `ProviderGap` carries a structural gap (missing provider/ext-host,
//!   unsupported or unknown invocation, invalid request, overload, closed
//!   mailbox).
//! - `Outcome::Into_Result()` maps `Delivered` to `Ok(value)` and every other
//!   outcome to a structured `Error_Common::Enum::IPCError`; it never maps a
//!   failure or gap to `Ok(Value::Null)` or `Ok(None)`.
//! - `ProviderError::From<Error_Common::Enum>` preserves the existing
//!   provider-path error text; `IntoCommon()` maps back to `IPCError`.
//!
//! ## Limits
//!
//! - The mapping to `Error_Common::Enum` is lossy: every provider error becomes
//!   one `IPCError` carrying the display text, matching the existing
//!   `ForwardCancellable` refusal shape.

/// Why a provider invocation failed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ProviderError {
	/// The existing provider path returned an error.
	Forward {
		/// Display text of the existing error.
		description: String,
	},

	/// A transport-style failure that the attempt policy may retry.
	Transient {
		/// Display text of the transient failure.
		description: String,
	},

	/// The invoker determined that the provider or extension host is
	/// unavailable.
	Unavailable {
		/// Provider kind label.
		kind: String,

		/// Invocation method.
		method: String,

		/// Why the provider/host is unavailable.
		reason: String,
	},

	/// The request was rejected before reaching the provider.
	InvalidRequest {
		/// Rejection reason.
		reason: String,
	},

	/// The operation's reply channel closed without an outcome.
	Lost,
}

impl ProviderError {
	/// Build a `Forward` error from the existing provider path error.
	pub fn FromCommon(error: Error_Common::ErrorCommon) -> Self {
		Self::Forward { description: error.to_string() }
	}

	/// Convert into the crate's common error type.
	pub fn IntoCommon(self) -> Error_Common::ErrorCommon {
		Error_Common::ErrorCommon::IPCError { Description: self.to_string() }
	}

	/// Whether the attempt policy may retry this error.
	pub fn Is_Retryable(&self) -> bool {
		matches!(self, Self::Transient { .. })
	}
}

impl From<Error_Common::ErrorCommon> for ProviderError {
	fn from(error: Error_Common::ErrorCommon) -> Self {
		Self::FromCommon(error)
	}
}

impl fmt::Display for ProviderError {
	fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
		match self {
			Self::Forward { description } => {
				write!(formatter, "provider forward failed: {description}")
			},

			Self::Transient { description } => {
				write!(formatter, "provider transient failure: {description}")
			},

			Self::Unavailable { kind, method, reason } => {
				write!(
					formatter,
					"provider {kind}::{method} unavailable: {reason}"
				)
			},

			Self::InvalidRequest { reason } => {
				write!(formatter, "invalid provider request: {reason}")
			},

			Self::Lost => {
				formatter.write_str("provider operation reply channel closed")
			},
		}
	}
}

/// A structural gap before or around a provider invocation.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ProviderGap {
	/// No provider is registered for the requested kind/document.
	MissingProvider {
		/// Provider kind label.
		kind: String,
	},

	/// The registration has no extension-host sidecar to invoke.
	MissingExtHost {
		/// Provider kind label.
		kind: String,

		/// Invocation method.
		method: String,

		/// Empty or missing sidecar identifier.
		sidecar: String,
	},

	/// No invocation surface could be derived for the provider kind.
	Unsupported {
		/// Provider kind label.
		kind: String,

		/// Why the kind is unsupported.
		reason: String,
	},

	/// The invocation method is not one of the derived invocation surfaces.
	UnknownInvocation {
		/// Provider kind label.
		kind: String,

		/// Rejected invocation method.
		method: String,
	},

	/// The request itself is malformed (for example an empty method).
	InvalidRequest {
		/// Rejection reason.
		reason: String,
	},

	/// Every in-flight permit was taken.
	Overloaded {
		/// Configured in-flight bound.
		max_in_flight: usize,
	},

	/// The completion mailbox was closed.
	Closed,
}

impl ProviderGap {
	/// Convert into the crate's common error type.
	pub fn IntoCommon(self) -> Error_Common::ErrorCommon {
		Error_Common::ErrorCommon::IPCError { Description: self.to_string() }
	}
}

impl fmt::Display for ProviderGap {
	fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
		match self {
			Self::MissingProvider { kind } => {
				write!(formatter, "no {kind} provider is registered")
			},

			Self::MissingExtHost { kind, method, sidecar } => {
				write!(
					formatter,
					"provider {kind}::{method} has no extension host \
					 (sidecar='{sidecar}')"
				)
			},

			Self::Unsupported { kind, reason } => {
				write!(formatter, "provider kind {kind} unsupported: {reason}")
			},

			Self::UnknownInvocation { kind, method } => {
				write!(
					formatter,
					"provider kind {kind} has no derived invocation '{method}'"
				)
			},

			Self::InvalidRequest { reason } => {
				write!(formatter, "invalid provider request: {reason}")
			},

			Self::Overloaded { max_in_flight } => {
				write!(
					formatter,
					"provider proactor overloaded (max_in_flight={max_in_flight})"
				)
			},

			Self::Closed => {
				formatter
					.write_str("provider proactor completion mailbox closed")
			},
		}
	}
}

/// Structured outcome of one provider operation.
#[derive(Clone, Debug, PartialEq)]
pub enum Outcome {
	/// The provider returned a value (possibly JSON `null`, which is a real
	/// provider reply and not a missing-provider gap).
	Delivered(Value),

	/// The invocation failed on its final attempt.
	Failed(ProviderError),

	/// A best-effort invocation exhausted its attempts; carries the last
	/// error.
	Degraded(ProviderError),

	/// A structural gap prevented admission or the provider/host is missing.
	Gap(ProviderGap),

	/// The operation exceeded its deadline.
	TimedOut,

	/// The operation was cancelled before settling.
	Cancelled,
}

impl Outcome {
	/// Whether this outcome carries a delivered provider value.
	pub fn Is_Delivered(&self) -> bool { matches!(self, Self::Delivered(_)) }

	/// The delivered value, when this outcome is `Delivered`.
	pub fn Value(&self) -> Option<&Value> {
		match self {
			Self::Delivered(value) => Some(value),

			_ => None,
		}
	}

	/// Convert into the provider-path result shape: only `Delivered` is
	/// `Ok`; every failure, gap, timeout and cancellation is a structured
	/// `IPCError`.
	pub fn Into_Result(self) -> Result<Value, Error_Common::ErrorCommon> {
		match self {
			Self::Delivered(value) => Ok(value),

			Self::Failed(error) | Self::Degraded(error) => {
				Err(error.IntoCommon())
			},

			Self::Gap(gap) => Err(gap.IntoCommon()),

			Self::TimedOut => {
				Err(Error_Common::ErrorCommon::IPCError {
					Description: "provider operation timed out".to_string(),
				})
			},

			Self::Cancelled => {
				Err(Error_Common::ErrorCommon::IPCError {
					Description: "provider operation cancelled".to_string(),
				})
			},
		}
	}

	/// Stable label for diagnostics and metrics.
	pub fn as_str(&self) -> &'static str {
		match self {
			Self::Delivered(_) => "Delivered",

			Self::Failed(_) => "Failed",

			Self::Degraded(_) => "Degraded",

			Self::Gap(_) => "Gap",

			Self::TimedOut => "TimedOut",

			Self::Cancelled => "Cancelled",
		}
	}

	/// Provider kind label carried by a gap, when this is a gap.
	pub fn gap_kind(&self) -> Option<&str> {
		match self {
			Self::Gap(gap) => {
				Some(match gap {
					ProviderGap::MissingProvider { kind }
					| ProviderGap::MissingExtHost { kind, .. }
					| ProviderGap::Unsupported { kind, .. }
					| ProviderGap::UnknownInvocation { kind, .. } => kind.as_str(),

					ProviderGap::InvalidRequest { .. }
					| ProviderGap::Overloaded { .. }
					| ProviderGap::Closed => "",
				})
			},

			_ => None,
		}
	}
}

/// Provider kind label helper used by errors and events.
pub(crate) fn Kind_Label(kind: ProviderType::DTOProviderType) -> String {
	format!("{kind:?}")
}

use std::fmt;

use Common::{
	Error::Common as Error_Common,
	LanguageFeature::DTO::ProviderType,
};
use serde_json::Value;
