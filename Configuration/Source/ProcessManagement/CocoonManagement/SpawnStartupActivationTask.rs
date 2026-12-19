//! # Mountain::ProcessManagement::CocoonManagement::SpawnStartupActivationTask: startup activation cascade
//!
//! ## Contract
//!
//! - `Fn(<SideCarIdentifier>, <Environment>)`: spawns the startup activation
//!   cascade: after 500 ms sends `*`, restores webview panels, seeds open
//!   documents and terminals, runs the `workspaceContains:` scan, waits 2 s,
//!   sends `onStartupFinished`, then fires root-config activation events.
//! - `MUST` stop the cascade when the initial `$activateByEvent("*")` request
//!   fails.
//! - Refuses a failed `*` burst by logging and returning (mechanism: `match`
//!   on the `SendRequest::Fn` `Result`).
//! - Refuses an `onStartupFinished` failure by logging and continuing
//!   (mechanism: `match` on the `Result`).
//!
//! ## Limits
//!
//! - Does not guarantee any activation event is delivered; the cascade is
//!   fire-and-forget from the caller's perspective.
//! - Does not retry a failed activation request.

use std::{sync::Arc, time::Duration};

use tokio::time::sleep;

use crate::{Environment::MountainEnvironment::MountainEnvironment, dev_log};

/// Spawns the fire-and-forget startup extension activation cascade.
pub(crate) fn Fn(
	SideCarIdentifier:&str,

	Environment:&Arc<MountainEnvironment>,
) {
	// Trigger startup extension activation. Cocoon is fully reactive -
	// it won't activate any extensions until Mountain tells it to.
	// Fire-and-forget: don't block on activation, and don't fail init if it
	// errors.
	//
	// Stock VS Code fires a cascade of activation events at boot:
	//   1. `*` - unconditional "activate anything that contributes *"
	//   2. `onStartupFinished` - queued extensions whose start may be deferred
	//      until after the first frame renders
	//   3. `workspaceContains:<pattern>` for each pattern any extension
	//      contributes, fired per matching workspace folder
	let SideCarID = SideCarIdentifier.to_string();

	let EnvironmentForActivation = Environment.clone();

	tauri::async_runtime::spawn(async move {
		// Small delay to let Cocoon finish processing the init response
		sleep(Duration::from_millis(500)).await;

		dev_log!("exthost", "Sending $activateByEvent(\"*\") to Cocoon");

		match crate::Vine::Client::SendRequest::Fn(
			&SideCarID,
			"$activateByEvent".to_string(),
			serde_json::json!({ "activationEvent": "*" }),
			30_000,
		)
		.await
		{
			Err(Error) => {
				dev_log!(
					"cocoon",
					"warn: [CocoonManagement] $activateByEvent(\"*\") failed: \
					 {}",
					Error
				);

				return;
			},

			Ok(_) => {},
		}

		dev_log!(
			"cocoon",
			"[CocoonManagement] Startup extensions activation (*) triggered"
		);

		super::RestoreWebviewPanels::Fn(&SideCarID, &EnvironmentForActivation)
			.await;

		super::SeedOpenDocuments::Fn(&SideCarID, &EnvironmentForActivation)
			.await;

		super::SeedOpenTerminals::Fn(&SideCarID, &EnvironmentForActivation)
			.await;

		super::FireWorkSpaceContainsEvents::Fn(
			&SideCarID,
			&EnvironmentForActivation,
		)
		.await;

		// Phase 3: onStartupFinished. Fire after the `*` burst has had a
		// moment to complete so late-binding extensions layered on top
		// of startup contributions resolve in the expected order.
		sleep(Duration::from_millis(2_000)).await;

		match crate::Vine::Client::SendRequest::Fn(
			&SideCarID,
			"$activateByEvent".to_string(),
			serde_json::json!({ "activationEvent": "onStartupFinished" }),
			30_000,
		)
		.await
		{
			Err(Error) => {
				dev_log!(
					"cocoon",
					"warn: [CocoonManagement] \
					 $activateByEvent(onStartupFinished) failed: {}",
					Error
				);
			},

			Ok(_) => {
				dev_log!(
					"cocoon",
					"[CocoonManagement] onStartupFinished activation triggered"
				);
			},
		}

		super::FireRootConfigActivationEvents::Fn(&EnvironmentForActivation)
			.await;
	});
}
