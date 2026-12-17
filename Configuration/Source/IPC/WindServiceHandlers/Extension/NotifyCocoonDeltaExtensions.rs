//! # Mountain::IPC::WindServiceHandlers::Extension::NotifyCocoonDeltaExtensions
//!
//! ## What this is
//!
//! Post-install/uninstall Cocoon notification: fire-and-forget
//! `$deltaExtensions` (`{toAdd, toRemove}`, 10 s timeout) then a single
//! `$activateByEvent("onStartupFinished")` burst so a new VSIX with that
//! trigger activates without a reload.
//!
//! ## What it refuses
//!
//! - Missing Cocoon or RPC failures: logged and swallowed; the activation burst
//!   is skipped when delta fails.

use serde_json::{Value, json};

use crate::{Vine, dev_log};

/// Cocoon sidecar identifier; matches
/// `CocoonManagement::CocoonSideCarIdentifier`.
const CocoonSideCarIdentifier:&str = "cocoon-main";

/// Timeout for fire-and-forget `$deltaExtensions` notifications; long
/// enough to survive a busy Cocoon but short enough that install
/// feedback isn't blocked on a stalled extension host.
const CocoonDeltaTimeoutMilliseconds:u64 = 10_000;

pub fn Fn(ToAdd:Vec<Value>, ToRemove:Vec<Value>) {
	tokio::spawn(async move {
		let Parameters = json!({
			"toAdd": ToAdd,
			"toRemove": ToRemove,
		});

		match crate::Vine::Client::SendRequest::Fn(
			&CocoonSideCarIdentifier.to_string(),
			"$deltaExtensions".to_string(),
			Parameters,
			CocoonDeltaTimeoutMilliseconds,
		)
		.await
		{
			Ok(Response) => {
				dev_log!(
					"extensions",
					"$deltaExtensions applied: {}",
					Response
				);
			},
			Err(Error) => {
				dev_log!(
					"extensions",
					"warn: $deltaExtensions failed (non-fatal): {}",
					Error
				);

				// Skip the activation burst when delta itself failed.
				return;
			},
		}

		// Only `onStartupFinished` is fired post-delta - the one event
		// guaranteed to be already satisfied by the time user
		// interaction could reach the install handler (lifecycle phase
		// Ready). Firing `"*"` would over-activate lazy extensions.
		for Event in ["onStartupFinished"] {
			let ActivationParameters = json!({ "activationEvent": Event });

			match crate::Vine::Client::SendRequest::Fn(
				&CocoonSideCarIdentifier.to_string(),
				"$activateByEvent".to_string(),
				ActivationParameters,
				CocoonDeltaTimeoutMilliseconds,
			)
			.await
			{
				Ok(Response) => {
					dev_log!(
						"extensions",
						"$activateByEvent({}) post-delta applied: {}",
						Event,
						Response
					);
				},
				Err(Error) => {
					dev_log!(
						"extensions",
						"warn: $activateByEvent({}) post-delta failed \
						 (non-fatal): {}",
						Event,
						Error
					);
				},
			}
		}
	});
}
