//! # LibraryMountain::Environment::Language::ReactorProviders::Proactor::Invocation: one provider invocation request and invoker

use std::{future::Future, pin::Pin, sync::Arc};

use Common::LanguageFeature::DTO::ProviderType;
use serde_json::Value;

use super::Outcome::ProviderError;

/// Surface targeted by one operation in the shared provider proactor.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Target {
	/// A `ProviderType::DTOProviderType` language-feature provider kind.
	Kind(ProviderType::DTOProviderType),

	/// A non-`ProviderType` ExtHost reverse protocol key from
	/// `Providers::Catalog::protocols()`, for example `ExtHostAuthentication`.
	Protocol(String),
}

/// One provider invocation routed through the proactor.
#[derive(Clone, Debug, PartialEq)]
pub struct Invocation {
	/// Provider kind the invocation targets.
	pub kind: ProviderType::DTOProviderType,

	/// Exact ExtHost reverse-RPC method, for example `$provideHover`.
	pub method: String,

	/// Sidecar identifier hosting the provider (`cocoon-main`).
	pub sidecar: String,

	/// Extension-host provider handle passed as the first wire argument.
	pub handle: u32,

	/// Wire arguments including the handle at index 0.
	pub arguments: Vec<Value>,

	/// Optional renderer request id / cancellation key.
	pub request_id: Option<String>,
}

/// One non-`ProviderType` protocol invocation routed through the shared
/// proactor.
#[derive(Clone, Debug, PartialEq)]
pub struct ProtocolInvocation {
	/// Protocol key from `Providers::Catalog::protocols()`.
	pub protocol: String,

	/// Exact protocol method name with its leading `$`, for example
	/// `$getSession`.
	pub method: String,

	/// Sidecar identifier hosting the provider (`cocoon-main`).
	pub sidecar: String,

	/// Raw wire arguments or payload forwarded unchanged.
	pub arguments: Value,

	/// Optional renderer request id / cancellation key.
	pub request_id: Option<String>,
}

/// Boxed future returned by an `Invoker`.
pub type InvokerFuture = Pin<
	Box<dyn Future<Output = Result<Value, ProviderError>> + Send + 'static>,
>;

/// Caller-supplied existing provider path. The proactor owns admission,
/// timeout, cancellation, routing and accounting; the invoker performs the
/// actual forward (in production `ForwardCancellable` to the sidecar).
pub type Invoker =
	Arc<dyn Fn(Invocation) -> InvokerFuture + Send + Sync + 'static>;

/// Caller-supplied existing protocol path. The proactor owns admission,
/// timeout, cancellation, routing and accounting; the invoker performs the
/// actual forward (in production the existing `ForwardCancellable` /
/// `SendRequest` path for the protocol wire).
pub type ProtocolInvoker =
	Arc<dyn Fn(ProtocolInvocation) -> InvokerFuture + Send + Sync + 'static>;
