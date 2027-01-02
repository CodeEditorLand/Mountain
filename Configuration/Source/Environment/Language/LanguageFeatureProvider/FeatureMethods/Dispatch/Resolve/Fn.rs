//! # LibraryMountain::Environment::Language::LanguageFeatureProvider::FeatureMethods::Dispatch::Resolve::Fn: validates the registration and forwards one resolve callback

/// Validates the registration and forwards one resolve callback.
///
/// # Errors
///
/// Propagates the sidecar forward failure as `Error_Common::Enum`.
pub(crate) async fn Fn(
	Environment: &crate::Environment::MountainEnvironment::MountainEnvironment,

	ProviderKind: ProviderType::DTOProviderType,

	Method: &str,

	Handle: u32,

	IDArgs: Vec<Value>,
) -> Result<Option<Value>, Error_Common::ErrorCommon> {
	crate::Environment::LanguageFeatureProvider::ProviderLookup::Lookup::ReconcileLifecycle::Fn(Environment);

	let Some(Registration) = Environment
		.ApplicationState
		.Extension
		.ProviderRegistration
		.GetProvider(Handle)
	else {
		dev_log!(
			"language",
			"warn: [Resolve] '{}' requested for unregistered provider handle {}",
			Method,
			Handle
		);

		#[cfg(feature = "ReactorProviders")]
		crate::Environment::Language::ReactorProviders::Proactor::Runtime::Runtime::Shared()
			.MissingProvider(ProviderKind)?;

		return Ok(None);
	};

	if Registration.ProviderType != ProviderKind {
		dev_log!(
			"language",
			"warn: [Resolve] '{}' requested with kind {:?} for provider handle {} registered as {:?}",
			Method,
			ProviderKind,
			Handle,
			Registration.ProviderType
		);

		#[cfg(feature = "ReactorProviders")]
		crate::Environment::Language::ReactorProviders::Proactor::Runtime::Runtime::Shared()
			.MissingProvider(ProviderKind)?;

		return Ok(None);
	}

	let Kind =
		Lifecycle::Types::Kind::TypesKindEnum::FromProvider(ProviderKind);

	let SessionID = Kind.and_then(|Kind| {
		IDArgs.first().and_then(|Value_| SessionIDOfArgument::Fn(Kind, Value_))
	});

	if let Some(Kind) = Kind {
		Lifecycle::EnsureProvider(Handle, Kind);

		if !Lifecycle::ResolveRequested(Handle, Kind, SessionID) {
			return Ok(None);
		}
	}

	let mut Args = Vec::with_capacity(1 + IDArgs.len());

	Args.push(json!(Handle));

	Args.extend(IDArgs);

	let Response = super::super::super::InvokeProviderMethod::Fn(
		Environment,
		&Registration,
		Method,
		Args,
	)
	.await?;

	if let Some(Kind) = Kind {
		Lifecycle::Resolved(Handle, Kind, SessionID);
	}

	Ok(match Response.is_null() {
		true => None,

		false => Some(Annotate::Fn(Handle, Response)),
	})
}

use Common::{
	Error::Common as Error_Common,
	LanguageFeature::DTO::{Position, ProviderType},
};
use serde_json::{Value, json};
use url::Url;

use crate::{Environment::LanguageFeatureProvider::Lifecycle, dev_log};
use super::{super::Annotation::Annotate, SessionIDOfArgument};
