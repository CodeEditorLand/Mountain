//! # LibraryMountain::ProcessManagement::InitializationData::Configuration::SendCocoonConfigurationChanged: configuration.changed notification
//!
//! ## Contract
//!
//! - `Fn(<Environment>, <Keys>, <Overrides>)`: sends the full
//!   `IConfigurationInitData` plus vanilla `IConfigurationChange` to Cocoon as
//!   the `configuration.changed` Vine notification.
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

/// Sends the full `IConfigurationInitData` plus vanilla
/// `IConfigurationChange` to Cocoon as the `configuration.changed` Vine
/// notification.
pub(crate) async fn Fn(
	Environment:&MountainEnvironment,

	Keys:Vec<String>,

	Overrides:Value,
) {

	let Parameters = json!({
		"change": { "keys": Keys, "overrides": Overrides },
		"configuration": super::ConstructConfigurationInitializationData::Fn(Environment),
	});

	#[cfg(feature = "ReactorBestEffort")]
	{
		let Submitted =
			crate::Environment::Transport::IPCProvider::ReactorBestEffort::Submit::Fn(
				"cocoon-main".to_string(),

				"configuration.changed".to_string(),

				Parameters,
			);

		if let Some(Detail) = DegradedDetail(&Submitted) {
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
		match crate::Vine::Client::Dispatch::SendNotification::Fn(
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

#[cfg(feature = "ReactorBestEffort")]
use ::Reactor::BestEffort::Outcome;

/// Describe a non-accepted best-effort notification outcome, or `None` when
/// the proactor accepted it (`Queued`/`Delivered`).
#[cfg(feature = "ReactorBestEffort")]
fn DegradedDetail(Submitted:&Outcome<()>) -> Option<String> {

	match Submitted {
		Outcome::Queued { .. } | Outcome::Delivered { .. } => None,

		Other => {
			Some(format!(
				"{} (kind={})",

				Other.detail().unwrap_or("notification not accepted"),

				Other.kind()
			))
		},
	}
}

use serde_json::{Value, json};

use crate::{Environment::MountainEnvironment::MountainEnvironment, dev_log};

#[cfg(all(test, feature = "ReactorBestEffort"))]
mod Test {
	use ::Reactor::BestEffort::Outcome;

	use super::DegradedDetail;

	#[test]
	fn queued_notification_is_accepted_and_degraded_outcome_is_described() {
		assert!(DegradedDetail(&Outcome::queued(())).is_none());

		assert!(DegradedDetail(&Outcome::delivered(())).is_none());

		let Detail = DegradedDetail(&Outcome::degraded(
			(),

			"no Tokio runtime; notification not scheduled",
		))
		.expect("degraded outcome must be reported");

		assert!(Detail.contains("no Tokio runtime"));

		assert!(Detail.contains("kind=degraded"));
	}
}
