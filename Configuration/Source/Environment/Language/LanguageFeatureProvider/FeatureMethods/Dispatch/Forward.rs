//! # LibraryMountain::Environment::Language::LanguageFeatureProvider::FeatureMethods::Dispatch::Forward: one provider request
//!
//! ## Contract
//!
//! - `Request(Environment, Provider, DocumentURI, Parameters) ->
//!   Result<Option<Value>, Error_Common::Enum>`: resolves the matching
//!   `ProviderType` provider for `DocumentURI`, invokes it with `[handle,
//!   Parameters...]`, and returns `None` when the provider is absent or the
//!   reply is `null`.
//! - `Request_Method(Environment, Provider, DocumentURI, Method, Parameters) ->
//!   Result<Option<Value>, Error_Common::Enum>`: the same for an explicit
//!   provider method name.
//! - `Request_Registration(Environment, Registration, Method, Parameters) ->
//!   Result<Option<Value>, Error_Common::Enum>`: the same for an already
//!   resolved registration, so a caller that identified the provider by its
//!   extHost handle (hierarchy traversal) does not repeat the URI lookup.
//! - `Request_With_Handle(Environment, Provider, DocumentURI, Parameters) ->
//!   Result<(Option<u32>, Option<Value>), Error_Common::Enum>`: the same as
//!   `Request` but also returns the resolved provider handle so the caller can
//!   record the reply's cache id and annotate it for a later resolve/release.
//! - `Request_Method_With_Handle(Environment, Provider, DocumentURI, Method,
//!   Parameters) -> Result<(Option<u32>, Option<Value>), Error_Common::Enum>`:
//!   the explicit-method variant of `Request_With_Handle`.
//! - Refuses a lookup or forward error as `Err(Error_Common::Enum)` (mechanism:
//!   `?`).
//!
//! ## Limits
//!
//! - Does not deserialise the reply; the caller owns the DTO shape.
//! - Does not distinguish an absent provider from a `null` reply.
//!
//! Because: every feature method repeated the lookup, invoke and null check;
//! one owner keeps the provider dispatch and refusal shape in step.

/// Request.
#[path = "Forward/Request.rs"]
pub mod Request;

/// Request_Method.
#[path = "Forward/Request_Method.rs"]
pub mod Request_Method;

/// Request_Registration.
#[path = "Forward/Request_Registration.rs"]
pub mod Request_Registration;

/// Request_With_Handle.
#[path = "Forward/Request_With_Handle.rs"]
pub mod Request_With_Handle;

/// Request_Method_With_Handle.
#[path = "Forward/Request_Method_With_Handle.rs"]
pub mod Request_Method_With_Handle;

use Common::{
	Error::Common as Error_Common,
	LanguageFeature::DTO::ProviderType,
};

use serde_json::{Value, json};

use url::Url;

use crate::ApplicationState::DTO::Extension::ProviderRegistrationDTO::ExtensionProviderRegistrationDTO as ProviderRegistrationDTO;
