//! # LibraryMountain::Environment::LanguageFeatureProvider::FeatureMethods::Forward: one provider request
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

use Common::{
	Error::Common as Error_Common,
	LanguageFeature::DTO::ProviderType,
};
use serde_json::{Value, json};
use url::Url;

use crate::ApplicationState::DTO::ProviderRegistrationDTO::ProviderRegistrationDTO;

/// Resolves the matching provider and invokes it with `[handle,
/// Parameters...]`.
pub(crate) async fn Request(
	Environment:&crate::Environment::MountainEnvironment::MountainEnvironment,

	Provider:ProviderType::Enum,

	Document_URI:&Url,

	Parameters:Vec<Value>,
) -> Result<Option<Value>, Error_Common::Enum> {
	let provider = super::super::ProviderLookup::GetMatchingProvider(
		Environment,
		Document_URI,
		Provider,
	)
	.await?;

	match provider {
		Some(registration) => {
			let mut Args:Vec<Value> = Vec::with_capacity(1 + Parameters.len());

			Args.push(json!(registration.Handle));

			Args.extend(Parameters);

			let response =
				super::InvokeProvider::Fn(Environment, &registration, Args)
					.await?;

			Ok(match response.is_null() {
				true => None,

				false => Some(response),
			})
		},

		None => Ok(None),
	}
}

/// Resolves the matching provider and invokes `Method` with
/// `[handle, Parameters...]`.
pub(crate) async fn Request_Method(
	Environment:&crate::Environment::MountainEnvironment::MountainEnvironment,

	Provider:ProviderType::Enum,

	Document_URI:&Url,

	Method:&str,

	Parameters:Vec<Value>,
) -> Result<Option<Value>, Error_Common::Enum> {
	let provider = super::super::ProviderLookup::GetMatchingProvider(
		Environment,
		Document_URI,
		Provider,
	)
	.await?;

	match provider {
		Some(registration) => {
			Request_Registration(
				Environment,
				&registration,
				Method,
				Parameters,
			)
			.await
		},

		None => Ok(None),
	}
}

/// Invokes an already resolved registration under `Method` with `[handle,
/// Parameters...]`.
pub(crate) async fn Request_Registration(
	Environment:&crate::Environment::MountainEnvironment::MountainEnvironment,

	Registration:&ProviderRegistrationDTO,

	Method:&str,

	Parameters:Vec<Value>,
) -> Result<Option<Value>, Error_Common::Enum> {
	let mut Args:Vec<Value> = Vec::with_capacity(1 + Parameters.len());

	Args.push(json!(Registration.Handle));

	Args.extend(Parameters);

	let response =
		super::InvokeProviderMethod::Fn(Environment, Registration, Method, Args)
			.await?;

	Ok(match response.is_null() {
		true => None,

		false => Some(response),
	})
}

/// Resolves the matching provider and invokes it with `[handle,
/// Parameters...]`, returning the resolved handle alongside the reply.
pub(crate) async fn Request_With_Handle(
	Environment:&crate::Environment::MountainEnvironment::MountainEnvironment,

	Provider:ProviderType::Enum,

	Document_URI:&Url,

	Parameters:Vec<Value>,
) -> Result<(Option<u32>, Option<Value>), Error_Common::Enum> {
	let provider = super::super::ProviderLookup::GetMatchingProvider(
		Environment,
		Document_URI,
		Provider,
	)
	.await?;

	match provider {
		Some(registration) => {
			let Handle = registration.Handle;

			let mut Args:Vec<Value> = Vec::with_capacity(1 + Parameters.len());

			Args.push(json!(Handle));

			Args.extend(Parameters);

			let response =
				super::InvokeProvider::Fn(Environment, &registration, Args)
					.await?;

			Ok((
				Some(Handle),
				match response.is_null() {
					true => None,

					false => Some(response),
				},
			))
		},

		None => Ok((None, None)),
	}
}

/// Resolves the matching provider and invokes `Method` with `[handle,
/// Parameters...]`, returning the resolved handle alongside the reply.
pub(crate) async fn Request_Method_With_Handle(
	Environment:&crate::Environment::MountainEnvironment::MountainEnvironment,

	Provider:ProviderType::Enum,

	Document_URI:&Url,

	Method:&str,

	Parameters:Vec<Value>,
) -> Result<(Option<u32>, Option<Value>), Error_Common::Enum> {
	let provider = super::super::ProviderLookup::GetMatchingProvider(
		Environment,
		Document_URI,
		Provider,
	)
	.await?;

	match provider {
		Some(registration) => {
			let Handle = registration.Handle;

			let response = Request_Registration(
				Environment,
				&registration,
				Method,
				Parameters,
			)
			.await?;

			Ok((Some(Handle), response))
		},

		None => Ok((None, None)),
	}
}
