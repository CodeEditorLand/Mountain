//! # LibraryMountain::Track::Effect::CreateEffectForRequest::Authentication::Secrets::ReadSecret: keyring secret reader

/// Reads one secret from the host keyring, logging and returning `None` on
/// failure. The value is never logged.
pub(in super::super) async fn Fn(
	Environment:&crate::Environment::MountainEnvironment::MountainEnvironment,

	Key:&str,
) -> Option<String> {

	match Environment
		.GetSecret(
			super::AuthSecretNamespace::Const.to_string(),

			Key.to_string(),
		)
		.await
	{
		Ok(Value) => Value,

		Err(Error) => {
			dev_log!(
				"ipc",

				"warn: [Authentication] secret read failed for '{}': {}",

				Key,

				Error
			);

			None
		},
	}
}

use Common::Secret::Provider::SecretProviderTrait as _;

use crate::dev_log;
