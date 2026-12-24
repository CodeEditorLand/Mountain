//! # LibraryMountain::Environment::Language::LanguageFeatureProvider::FeatureMethods::Dispatch::Resolve::Release: fn

use Common::{
	Error::Common as Error_Common,
	LanguageFeature::DTO::{Position, ProviderType},
};
use serde_json::{Value, json};
use url::Url;
use crate::{Environment::LanguageFeatureProvider::Lifecycle, dev_log};
use super::SendLifecycleNotification;
use super::SessionIdOfArgument;

/// Validates the registration, releases the session and sends one `$release*`
/// notification to the extension host.
pub(crate) async fn Fn(
	Environment:&crate::Environment::MountainEnvironment::MountainEnvironment,

	ProviderKind:ProviderType::Enum,

	Method:&str,

	Handle:u32,

	Id:Value,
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

	if let Some(Kind) = Lifecycle::Types::Kind::Enum::FromProvider(ProviderKind) {
		Lifecycle::EnsureProvider(Handle, Kind);

		let SessionId = SessionIdOfArgument::Fn(Kind, &Id);

		Lifecycle::Released(Handle, Kind, SessionId);
	}

	let Args = json!([json!(Handle), Id]);

	SendLifecycleNotification::Fn(Method, Args).await;

	Value::Null
}
