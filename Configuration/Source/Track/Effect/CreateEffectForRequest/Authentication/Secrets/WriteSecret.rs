//! # LibraryMountain::Track::Effect::CreateEffectForRequest::Authentication::Secrets::WriteSecret: keyring secret writer

use Common::Secret::Provider::Trait as _;

/// Writes one secret to the host keyring. The value is never logged.
pub(in super::super) async fn Fn(
	Environment:&crate::Environment::MountainEnvironment::MountainEnvironment,

	Key:&str,

	Value:&str,
) -> Result<(), String> {
	Environment
		.StoreSecret(
			super::AuthSecretNamespace::Const.to_string(),
			Key.to_string(),
			Value.to_string(),
		)
		.await
		.map_err(|Error| Error.to_string())
}
