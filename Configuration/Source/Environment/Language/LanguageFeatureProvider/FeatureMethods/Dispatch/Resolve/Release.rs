//! # LibraryMountain::Environment::Language::LanguageFeatureProvider::FeatureMethods::Dispatch::Resolve::Release: validates the registration, releases the session and sends one `$release*` notification to the extension host

/// Validates the registration, releases the session and sends one `$release*`
/// notification to the extension host.
///
/// The `$release*` call is a fire-and-forget notification with no reply, so it
/// is not a provider invocation and stays on `SendLifecycleNotification` under
/// `ReactorProviders`.
pub(crate) async fn Fn(
	Environment: &crate::Environment::MountainEnvironment::MountainEnvironment,

	ProviderKind: ProviderType::DTOProviderType,

	Method: &str,

	Handle: u32,

	ID: Value,
) -> Value {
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

		return Value::Null;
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

		return Value::Null;
	}

	if let Some(Kind) =
		Lifecycle::Types::Kind::TypesKindEnum::FromProvider(ProviderKind)
	{
		Lifecycle::EnsureProvider(Handle, Kind);

		let SessionID = SessionIDOfArgument::Fn(Kind, &ID);

		Lifecycle::Released(Handle, Kind, SessionID);
	}

	SendLifecycleNotification::Fn(Method, json!([json!(Handle), ID])).await;

	Value::Null
}

use Common::{
	Error::Common as Error_Common,
	LanguageFeature::DTO::{Position, ProviderType},
};
use serde_json::{Value, json};
use url::Url;

use crate::{Environment::LanguageFeatureProvider::Lifecycle, dev_log};
use super::{SendLifecycleNotification, SessionIDOfArgument};
