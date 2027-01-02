//! # LibraryMountain::Environment::Language::ReactorProviders::Proactor::Event: one routed completion

/// One provider operation completion observed at the proactor sink or the
/// completion broadcast channel.
#[derive(Clone, Debug, PartialEq)]
pub struct CompletionEvent {
	/// Generational operation key for a settled operation, `None` for a
	/// pre-admission gap.
	pub key: Option<RequestKey>,

	/// Provider kind when known (always known for a pre-admission gap and for
	/// `Delivered`/`Failed`/`Degraded` settlements; looked up for
	/// `Cancelled`/`TimedOut`).
	pub kind: Option<ProviderType::DTOProviderType>,

	/// Protocol key when the operation targeted a non-`ProviderType` protocol
	/// (`None` for provider-kind operations).
	pub protocol: Option<String>,

	/// Invocation method or `"unknown"` when the surface could not be
	/// resolved.
	pub method: String,

	/// Structured outcome of the operation or gap.
	pub outcome: Outcome,
}

use Common::LanguageFeature::DTO::ProviderType;
use Reactor::RequestSlab::RequestKey;

use super::Outcome::Outcome;
