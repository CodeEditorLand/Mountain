//! # LibraryMountain::ProcessManagement::InitializationData::Configuration::SendCocoonConfigurationChanged: configuration.changed notification
//!
//! ## Contract
//!
//! - `Fn(<Environment>, <Keys>, <Overrides>)`: sends the full
//!   `IConfigurationInitData` plus vanilla `IConfigurationChange` to Cocoon as
//!   the `configuration.changed` Vine notification. Send failures are logged
//!   and swallowed.
//!
//! ## Limits
//!
//! - Does not await delivery confirmation or retry.

use serde_json::{Value, json};

use crate::{Environment::MountainEnvironment::MountainEnvironment, dev_log};

/// Sends the full `IConfigurationInitData` plus vanilla
/// `IConfigurationChange` to Cocoon as the `configuration.changed` Vine
/// notification. Send failures are logged and swallowed.
pub(crate) async fn Fn(
	Environment:&MountainEnvironment,

	Keys:Vec<String>,

	Overrides:Value,
) {
	let Configuration =
		super::ConstructConfigurationInitializationData::Fn(Environment);

	let Payload = json!({
		"change": { "keys": Keys, "overrides": Overrides },
		"configuration": Configuration,
	});

	match crate::Vine::Client::Dispatch::SendNotification::Fn(
		"cocoon-main".to_string(),
		"configuration.changed".to_string(),
		Payload,
	)
	.await
	{
		Ok(()) => {},

		Err(Error) => {
			dev_log!(
				"config",
				"warn: [InitializationData] configuration.changed Cocoon \
				 notify failed: {:?}",
				Error
			);
		},
	}
}
