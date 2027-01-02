//! # LibraryMountain::ProcessManagement::InitializationData::Configuration::SendCocoonConfigurationChanged: configuration.changed notification
//!
//! ## Contract
//!
//! - `Fn(<Environment>, <Change>)`: sends the full `IConfigurationInitData`
//!   plus the typed vanilla `IConfigurationChange` (`Change::Payload`) to
//!   Cocoon as the `configuration.changed` Vine notification.
//! - With `ReactorBestEffort` off it awaits
//!   `Vine::Client::Dispatch::SendNotification::Fn` and logs and swallows send
//!   failures (the original path).
//! - With `ReactorBestEffort` on it submits the notification through
//!   `ReactorBestEffort::Submit::Fn`; an accepted (`Queued`/`Delivered`)
//!   submission is silent and any other outcome is logged with its detail and
//!   kind, so the caller still never awaits delivery or propagates an error.
//!
//! ## Limits
//!
//! - Does not await delivery confirmation or retry.

/// Sends the full `IConfigurationInitData` plus the typed vanilla
/// `IConfigurationChange` to Cocoon as the `configuration.changed` Vine
/// notification.
pub(crate) async fn Fn(Environment: &MountainEnvironment, Change: Change) {
	let Configuration =
		super::ConstructConfigurationInitializationData::Fn(Environment).await;

	let Parameters = json!({
		"change": Change.Payload(),
		"configuration": Configuration,
	});

	#[cfg(feature = "ReactorBestEffort")]
	{
		if let Some(Detail) = Hosted::Execution::Recovery::Outcome::Describe(&crate::Environment::Transport::IPCProvider::ReactorBestEffort::Submit::Fn(
				"cocoon-main".to_string(),

				"configuration.changed".to_string(),

				Parameters,
			)) {
			dev_log!(
				"config",

				"warn: [InitializationData] configuration.changed Cocoon \
				 notify degraded: {}",
				Detail
			);
		}
	}

	#[cfg(not(feature = "ReactorBestEffort"))]
	{
		match Vine::Client::Dispatch::SendNotification::Fn(
			"cocoon-main".to_string(),
			"configuration.changed".to_string(),
			Parameters,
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
}

use serde_json::json;

use crate::{
	Environment::{
		ConfigurationProvider::Runtime::Change::Change,
		MountainEnvironment::MountainEnvironment,
	},
	dev_log,
};

#[cfg(all(test, feature = "ReactorBestEffort"))]
mod Test {
	use ::Hosted::Execution::BestEffort::Outcome::Outcome;
	use Hosted::Execution::Recovery::Outcome::Describe;

	#[test]
	fn queued_notification_is_accepted_and_degraded_outcome_is_described() {
		assert!(Describe(&Outcome::queued(())).is_none());

		assert!(Describe(&Outcome::delivered(())).is_none());

		let Detail = Describe(&Outcome::degraded(
			(),
			"no Tokio runtime; notification not scheduled",
		))
		.expect("degraded outcome must be reported");

		assert!(Detail.contains("no Tokio runtime"));

		assert!(Detail.contains("kind=degraded"));
	}
}
